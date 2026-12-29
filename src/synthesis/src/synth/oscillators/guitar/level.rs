// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud the Guitar's settings make each ringing note, worked out before any note sounds: the level that makes the
//! note as loud as the same note of its mode's first preset, so that a change of the strings, the pickups, Tone or the
//! hand changes the tone and not the loudness.
//!
//! Each note is played on a string at rest by the hands' own stroke. The power that the ear gets from each partial over a
//! time that starts with the stroke is its velocity as the pickups hear it, through their circuit and the ear's
//! weighting, squared, times how long it lasts: a partial that falls as `e^(-d t)` gives `(1 - e^(-2 d T)) / (2 d)` of
//! its power at the start over a time `T`. The note rings with no hand on it, so that a muted note starts as strongly as
//! a ringing one and stays shorter, and so softer as a whole. A soft way of playing is read with the stroke of its
//! mode's first preset, so that it stays softer than that stroke. What a fretless's fingerboard takes besides, which no
//! sum over partials gives, is made up as it was read from its notes (`board_loss`).

use std::sync::{LazyLock, OnceLock};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units::PAIR;

use super::board::board_loss;
use super::electric::{PickupCircuit, PickupPlaces};
use super::fingering::{OpenTuning, HIGHEST_FRET};
use super::modal::{HeardPartial, ModalString};
use super::presets::PRESETS;
use super::settings::{GuitarMode, GuitarOscillators};
use super::strings::StringPhysics;
use super::touches::{GuitarHands, HandDraw, REFERENCE_VELOCITY};
use super::{MODE, MWAH};
use crate::constants::spec::OSCILLATORS;
use crate::dsp::ear_weighting::{ear_power, ear_weighting};
use crate::dsp::{decibel_gain, Biquad, SQUARED};
use crate::synth::note_details::LanePlace;
use crate::synth::oscillators::PlacedNote;

/// The sample rate the notes are worked out at, in hertz, so that a level is the same at every rate.
const REFERENCE_RATE: f64 = 48_000.0;
/// How much of each note counts, in seconds from its start.
const HEARD_SECONDS: f64 = 0.5;
/// The most that a note is turned up, in decibels: a guard for a sound that leaves almost nothing of a note, and no part
/// of the balance.
const MOST_LEVEL_DECIBELS: f64 = 40.0;

/// A number for each fret of each string, the open string first.
pub(crate) type ByFret = Vec<Vec<f64>>;

/// The first preset of a mode, as its oscillators' settings, and the power of each of its notes in each tuning, worked
/// out the first time it is asked for.
struct FirstSound {
    mode: GuitarMode,
    settings: GuitarOscillators,
    powers: Vec<(OpenTuning, OnceLock<ByFret>)>,
}

/// The first preset of each mode.
static FIRST_SOUNDS: LazyLock<Vec<FirstSound>> = LazyLock::new(|| {
    let to_oscillators = |sound: Data| sound.get(OSCILLATORS).map(GuitarOscillators::from_data);
    let oscillators: Vec<GuitarOscillators> =
        PRESETS.iter().filter_map(|preset| to_oscillators(preset.to_data())).collect();
    let first = |mode: &GuitarMode| {
        let settings = oscillators.iter().find(|settings| settings.get(&MODE) == *mode)?.clone();
        let powers = OpenTuning::ALL.iter().map(|tuning| (*tuning, OnceLock::new())).collect();
        Some(FirstSound { mode: *mode, settings, powers })
    };
    GuitarMode::ALL.iter().filter_map(first).collect()
});

impl FirstSound {
    /// The power of each of its notes on strings tuned as given; none where its mode has no such tuning.
    fn powers_in(&self, tuning: OpenTuning) -> Option<&ByFret> {
        let mut settings = self.settings.clone();
        settings.set(self.mode.table().tuning, Some(tuning)).ok()?;
        let (_, powers) = self.powers.iter().find(|(own, _)| *own == tuning)?;
        Some(powers.get_or_init(|| ringing_powers(&settings)))
    }
}

/// The first preset of the mode of some settings.
fn first_sound(settings: &GuitarOscillators) -> Option<&'static FirstSound> {
    let mode = settings.get(&MODE);
    FIRST_SOUNDS.iter().find(|first| first.mode == mode)
}

/// What each note of some settings is multiplied by, by its string and its fret, to ring as loud as the same note of the
/// first preset of their mode.
pub(crate) fn matching_levels(settings: &GuitarOscillators) -> ByFret {
    let own = ringing_powers(settings);
    let first = first_sound(settings).and_then(|first| first.powers_in(settings.tuning()));
    let first = first.unwrap_or(&own);
    let is_fretless = settings.hands().fretless.is_some();
    let mwah = settings.get(&MWAH) as f64;
    let taken = |fret: i64| if is_fretless { board_loss(mwah, fret) } else { 0.0 };
    let most = decibel_gain(MOST_LEVEL_DECIBELS);
    let of_string = |(first, own): (&Vec<f64>, &Vec<f64>)| {
        let level = |((first, own), fret): ((&f64, &f64), i64)| {
            ((first / own).sqrt() * decibel_gain(-taken(fret))).min(most)
        };
        first.iter().zip(own).zip(0..).map(level).collect()
    };
    first.iter().zip(&own).map(of_string).collect()
}

/// The power that the ear gets from each note of some settings, played with their own stroke and left to ring.
fn ringing_powers(settings: &GuitarOscillators) -> ByFret {
    let guitar = ReferenceGuitar::new(settings);
    let hands = ringing_hands(settings);
    let of_string = |string: usize| {
        (0..=HIGHEST_FRET).map(|fret| guitar.ringing_power(string, fret, &hands)).collect()
    };
    (0..guitar.strings.len()).map(of_string).collect()
}

/// The hands of some settings as their notes are read: with the stroke of their mode's first preset for a soft way of
/// playing, else with their own.
fn ringing_hands(settings: &GuitarOscillators) -> GuitarHands {
    let own = settings.hands();
    if own.played_with.is_soft() {
        with_first_stroke(settings, own)
    } else {
        own
    }
}

/// The hands of some settings with the stroke of their mode's first preset: what it is played with, where and how hard.
fn with_first_stroke(settings: &GuitarOscillators, own: GuitarHands) -> GuitarHands {
    let Some(first) = first_sound(settings) else { return own };
    let GuitarHands { played_with, pick_position, hardness, .. } = first.settings.hands();
    GuitarHands { played_with, pick_position, hardness, ..own }
}

/// A Guitar on which the notes are played: its strings, each string's pickups and their circuit.
struct ReferenceGuitar {
    strings: Vec<(StringPhysics, PickupPlaces)>,
    circuit: PickupCircuit,
    ear: [Biquad; PAIR],
}

impl ReferenceGuitar {
    /// The Guitar that some settings build.
    fn new(settings: &GuitarOscillators) -> ReferenceGuitar {
        let table = settings.table();
        let strings = (table.strung)(settings);
        let count = strings.len();
        let heard = |(index, physics)| (physics, (table.pickups)(settings, index, count));
        ReferenceGuitar {
            strings: strings.into_iter().enumerate().map(heard).collect(),
            circuit: (table.circuit)(settings, REFERENCE_RATE),
            ear: ear_weighting(REFERENCE_RATE),
        }
    }

    /// One string right after some hands have played it at a fret, no palm on it.
    fn struck(&self, string: usize, fret: i64, hands: &GuitarHands) -> ModalString {
        let (physics, pickups) = self.strings[string];
        let mut played = ModalString::new(physics, pickups, REFERENCE_RATE);
        let place = LanePlace::new(string, fret);
        let note = PlacedNote { place, velocity: REFERENCE_VELOCITY, ..PlacedNote::default() };
        let open_hands = GuitarHands { always_palm_mute: false, ..*hands };
        open_hands.strike(&mut played, &note, HandDraw::default());
        played
    }

    /// The power that the ear gets from a note that some hands play and leave to ring.
    fn ringing_power(&self, string: usize, fret: i64, hands: &GuitarHands) -> f64 {
        let of_partial = |partial: HeardPartial| {
            let HeardPartial { frequency, decay, velocity } = partial;
            let passed = velocity * self.circuit.gain_at(frequency, REFERENCE_RATE);
            let lasts = (1.0 - (-2.0 * decay * HEARD_SECONDS).exp()) / (2.0 * decay);
            passed.powi(SQUARED) * ear_power(&self.ear, frequency, REFERENCE_RATE) * lasts
        };
        self.struck(string, fret, hands).heard_partials().map(of_partial).sum()
    }
}
