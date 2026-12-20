// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's analog drift: each instrument's oscillators and band set a little off by its own parts, Wander's weather that
//! never repeats moving the pitches (a part shared by every oscillator and a part each its own, which Spread makes larger
//! for the swarm's further oscillators) and the band, and each
//! oscillator's cycle a hair longer or shorter than the last, its height with it (`.claude/notes/research/
//! virtual_analog.md`, sections 2.1 and P1; `.claude/notes/synthesis/DRONE.md`, section 5).

use super::swarm::{slot, Swarm, COMPANION_SLOT, MOST_VOICES};
use crate::dsp::four_stages::draw;
use crate::dsp::weather::Weather;
use crate::dsp::{CENTS_A_SEMITONE, GOLDEN_GAMMA, HALF};
use crate::synth::oscillators::free_phase;

/// How many oscillators drift: every one the ring can hold.
const DRIFTING: usize = MOST_VOICES;
/// How far each instrument's oscillators sit off their tuning for good at most, in cents, and its band, in octaves.
const MOST_SPREAD_CENTS: f64 = 3.0;
const MOST_BAND_SPREAD: f64 = 0.1;
/// Wander at full: the pitches' weather's spread in cents, the band's in octaves, and how far a cycle's length strays,
/// as a share of it.
const WANDER_CENTS: f64 = 12.0;
const WANDER_OCTAVES: f64 = 0.6;
const MOST_JITTER: f64 = 0.001;
/// The share of each oscillator's wander that both share, as one supply moves them together.
const SHARED: f64 = 1.0 / 3.0;
/// The weathers a note reads: the shared one, then one for each draw of the swarm's, the oscillators' own and, in the
/// companion's slot, the band's.
const WEATHERS: usize = DRIFTING + 2;
const SHARED_WEATHER: usize = 0;
const BAND_WEATHER: usize = 1 + COMPANION_SLOT;

/// What sets one instrument's Drone apart from another's: each oscillator's tuning in cents, and its band's in octaves.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DriftUnit {
    spread_cents: [f64; DRIFTING],
    band_spread: f64,
    seed: u64,
}

impl DriftUnit {
    /// An instrument's parts, drawn from its number.
    pub(super) fn seeded(number: u64) -> DriftUnit {
        let seed = number.wrapping_mul(GOLDEN_GAMMA) | 1;
        let random = f64::from_bits(seed);
        let signed = |place: usize| 2.0 * free_phase(random, place) - 1.0;
        DriftUnit {
            spread_cents: std::array::from_fn(|place| MOST_SPREAD_CENTS * signed(slot(place))),
            band_spread: MOST_BAND_SPREAD * signed(COMPANION_SLOT),
            seed,
        }
    }
}

/// Where the drift moves the pitches and the band at a moment: each oscillator in half steps, the band in octaves.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Drifted {
    pub(super) semitones: [f64; DRIFTING],
    pub(super) octaves: f64,
}

/// What a voice's drift keeps: how many oscillators of the ring drift and how many times its own weather moves each,
/// the note's weathers, the draws of its cycles' strays, and each oscillator's stray for the cycle it is in, as a share
/// of its step.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DriftState {
    voices: usize,
    own_scales: [f64; DRIFTING],
    weathers: [Weather; WEATHERS],
    noise: u64,
    strays: [f64; DRIFTING],
}

impl DriftState {
    /// A note's drift for a ring, its weathers seeded by the note and the instrument, so that every export is alike.
    pub(super) fn begin(&mut self, random: f64, unit: &DriftUnit, swarm: &Swarm) {
        let note = random.to_bits() ^ unit.seed;
        self.voices = swarm.voices();
        self.own_scales = *swarm.drift_scales();
        self.weathers = std::array::from_fn(|place| {
            Weather::new(note.wrapping_add((place as u64 + 1).wrapping_mul(GOLDEN_GAMMA)))
        });
        self.noise = note | 1;
        self.strays = [0.0; DRIFTING];
    }

    /// Where Wander at a share of full moves the ring's pitches and the band, seconds into the note, each oscillator's
    /// own weather some times its own, the instrument's spread added.
    pub(super) fn drifted(&self, seconds: f64, wander: f64, unit: &DriftUnit) -> Drifted {
        let shared = self.weathers[SHARED_WEATHER].at(seconds);
        let semitones = std::array::from_fn(|place| {
            if place >= self.voices {
                return 0.0;
            }
            let own = self.own_scales[place] * self.weathers[1 + slot(place)].at(seconds);
            let weather = SHARED.sqrt() * shared + (1.0 - SHARED).sqrt() * own;
            (unit.spread_cents[place] + wander * WANDER_CENTS * weather) / CENTS_A_SEMITONE
        });
        let octaves =
            unit.band_spread + wander * WANDER_OCTAVES * self.weathers[BAND_WEATHER].at(seconds);
        Drifted { semitones, octaves }
    }

    /// An oscillator's cycle begun: its length strays anew, by a share of full Wander's stray.
    #[inline]
    pub(super) fn begin_cycle(&mut self, place: usize, wander: f64) {
        self.strays[place] = wander * MOST_JITTER * draw(&mut self.noise);
    }

    /// The share an oscillator's step strays by this cycle.
    #[inline]
    pub(super) fn stray(&self, place: usize) -> f64 {
        self.strays[place]
    }

    /// The share its height strays by: half its step's, as a comparator's threshold moves both.
    #[inline]
    pub(super) fn height(&self, place: usize) -> f64 {
        1.0 + HALF * self.strays[place]
    }
}
