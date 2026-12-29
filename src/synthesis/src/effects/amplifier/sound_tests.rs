// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person hears of the Amplifier when they play harder, stop, or play nothing.

use std::f64::consts::TAU;
use std::ops::Range;

use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::settings::Settings;

use super::models::BRITISH;
use super::{AmplifierEffect, GuitarAmplifier, GAIN, MASTER};
use crate::dsp::circuit::{Circuit, CircuitControl, CircuitControls, CircuitElement, SupplyShares};
use crate::dsp::testing::{decibels, sine, RATE, SECOND, TENTH_SECOND};
use crate::dsp::volts::{InputVolts, VOLTS_A_SAMPLE};
use crate::dsp::{PERCENT, TWICE};

#[global_allocator]
static ALLOCATOR: AllocDisabler = AllocDisabler;

/// The root mean square that a guitar's hard chord comes in at.
pub(super) const HARD_CHORD_VOLTS: f64 = 0.14;
/// The note that is played, in hertz.
const NOTE_HERTZ: f64 = 220.0;
/// Every end of Gain and Master, and a place between.
const GAINS_AND_MASTERS: [(i64, i64); 5] = [(0, 0), (0, 100), (100, 0), (100, 100), (40, 50)];
/// How long a note's end is listened to, and when every sample of it is 0.
const LISTENED: usize = 4 * SECOND;
const SILENT_AFTER: usize = 3 * SECOND;
/// The rate that the preamp plays at, eight times 48 kHz, how long it plays a tone and the last part that is read, in
/// seconds.
const PREAMP_RATE: f64 = 384_000.0;
const PLAYED_SECONDS: f64 = 0.5;
const READ_SECONDS: f64 = 0.1;
/// The harmonics over the fundamental that are read.
const OVER_THE_FUNDAMENTAL: std::ops::RangeInclusive<usize> = 2..=12;

/// The effect with Gain and Master at places.
fn at(gain: i64, master: i64) -> AmplifierEffect {
    let mut effect = AmplifierEffect::of(Settings::default());
    assert!(effect.set(&GAIN, Some(gain)).is_ok());
    assert!(effect.set(&MASTER, Some(master)).is_ok());
    effect
}

fn amplifier(effect: &AmplifierEffect) -> GuitarAmplifier {
    GuitarAmplifier::new(effect, InputVolts::new(1.0), RATE)
}

/// A sine at a level of some volts, its root mean square.
fn tone(hertz: f64, volts: f64, place: usize) -> f64 {
    sine(hertz, volts * TWICE.sqrt() / VOLTS_A_SAMPLE, place)
}

/// What an amplifier makes of a tone at a level of some volts, over some samples.
fn heard(
    amplifier: &mut GuitarAmplifier,
    hertz: f64,
    volts: f64,
    places: Range<usize>,
) -> Vec<f64> {
    places.map(|place| amplifier.process(tone(hertz, volts, place))).collect()
}

/// The level in decibels of some samples.
fn level(samples: &[f64]) -> f64 {
    let power = samples.iter().map(|sample| sample * sample).sum::<f64>() / samples.len() as f64;
    decibels(power.sqrt())
}

/// The harmonics that the preamp adds to a hard chord's level at a place of Gain, as a share of the fundamental, all of
/// the lows going through its stages.
fn preamp_harmonics(gain: f64) -> f64 {
    let values = CircuitControls::default()
        .with(CircuitControl::Gain, gain)
        .with(CircuitControl::BassDrive, PERCENT);
    let elements = BRITISH.elements;
    let is_network = |element: &CircuitElement| matches!(element, CircuitElement::Network { .. });
    let end = elements.iter().position(is_network).unwrap_or(elements.len());
    let mut preamp = Circuit::new(&elements[..end], &values, PREAMP_RATE);
    let turn = |harmonic: usize, place: usize| {
        TAU * NOTE_HERTZ * harmonic as f64 * place as f64 / PREAMP_RATE
    };
    let peak = HARD_CHORD_VOLTS * TWICE.sqrt();
    let played: Vec<f64> = (0..(PLAYED_SECONDS * PREAMP_RATE) as usize)
        .map(|place| preamp.process(peak * turn(1, place).sin(), &SupplyShares::AT_REST))
        .collect();
    let read = &played[played.len() - (READ_SECONDS * PREAMP_RATE) as usize..];
    let harmonic_level = |harmonic: usize| -> f64 {
        let sum = |wave: fn(f64) -> f64| -> f64 {
            let turned = |(place, sample): (usize, &f64)| sample * wave(turn(harmonic, place));
            read.iter().enumerate().map(turned).sum()
        };
        sum(f64::sin).hypot(sum(f64::cos))
    };
    OVER_THE_FUNDAMENTAL.map(harmonic_level).fold(0.0, f64::hypot) / harmonic_level(1)
}

/// A person who plays nothing hears nothing: every sample is exactly 0 at every end of Gain and Master.
#[test]
fn silence_stays_silent() {
    for (gain, master) in GAINS_AND_MASTERS {
        let mut amplifier = amplifier(&at(gain, master));
        assert!((0..SECOND).all(|_| amplifier.process(0.0) == 0.0), "Gain {gain}, Master {master}");
    }
}

/// After a note has ended the sound is 60 dB under its level within a second, and every sample is 0 within three.
#[test]
fn the_sound_ends_with_the_note() {
    let (low, loud, most_left) = (110.0, 0.6, -60.0);
    for (gain, master) in GAINS_AND_MASTERS {
        let mut amplifier = amplifier(&at(gain, master));
        let note = heard(&mut amplifier, low, loud, 0..SECOND);
        let ending = heard(&mut amplifier, low, 0.0, 0..LISTENED);
        let left = level(&ending[SECOND..SECOND + TENTH_SECOND]) - level(&note[SECOND / 2..]);
        assert!(left < most_left, "Gain {gain}, Master {master}: {left:.0} dB");
        assert!(ending[SILENT_AFTER..].iter().all(|sample| *sample == 0.0), "Gain {gain}");
    }
}

/// A hard chord is clean at Gain 10, at the edge at 40, crunches at 70 and is distorted whole at 100.
#[test]
fn breakup_grows_with_gain() {
    let gains = [10.0, 40.0, 70.0, 100.0];
    let (most_clean, least_edge, least_crunch) = (0.03, 0.07, 0.30);
    let (least_full, most_full) = (0.38, 0.50);
    let harmonics = gains.map(preamp_harmonics);
    let [clean, edge, crunch, full] = harmonics;
    assert!(clean < most_clean && edge > least_edge && crunch > least_crunch, "{harmonics:.3?}");
    assert!((least_full..most_full).contains(&full), "{harmonics:.3?}");
}

/// Playing takes no memory, whatever is played and while a control moves.
#[test]
fn playing_allocates_nothing() {
    let (gain, turned_gain, master) = (40, 90, 50);
    let mut before = amplifier(&at(gain, master));
    let mut played = amplifier(&at(turned_gain, master));
    assert_no_alloc(|| {
        played.carry(&mut before);
        for place in 0..SECOND {
            played.process(tone(NOTE_HERTZ, HARD_CHORD_VOLTS, place));
        }
    });
}

/// A sample that is not a number leaves the Amplifier able to play: a tenth of a second later every sample is one.
#[test]
fn a_sample_that_is_not_a_number_passes() {
    let mut amplifier = amplifier(&AmplifierEffect::of(Settings::default()));
    amplifier.process(f64::NAN);
    let out = heard(&mut amplifier, NOTE_HERTZ, HARD_CHORD_VOLTS, 0..SECOND);
    assert!(out[TENTH_SECOND..].iter().all(|sample| sample.is_finite()));
}
