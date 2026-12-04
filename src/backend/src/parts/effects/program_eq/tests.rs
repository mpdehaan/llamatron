// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's sound measured: flat at rest, the low boost and cut at one frequency, the high peak on its step and
//! its width, the shelf, and knobs that glide when moved.

use llamatron_names::frequency_words as words;
use rmpv::Value;

use super::steps::HIGH_STEPS;
use super::*;
use crate::dsp::testing::{sine, HALF_SECOND, RATE, SECOND, TENTH_SECOND};
use crate::dsp::DECIBELS_A_POWER_DECADE;
use crate::parts::effects::knobs::{Knob, KNOB_COUNT};

/// A quiet level, under where the color bends the sound, and a knob turned all the way.
const QUIET: f64 = 0.01;
const FULL: f64 = 1.0;

/// A Program EQ from pairs of its spec's keys and values.
fn program_eq(pairs: &[(&str, Value)]) -> ProgramEq {
    let spec = Value::Map(
        pairs
            .iter()
            .map(|(key, value)| (Value::from(*key), value.clone()))
            .collect(),
    );
    ProgramEq::compiled(&spec, RATE)
}

/// The level in decibels of a quiet steady sine at some hertz through a Program EQ, once it has settled, against the
/// sine's own.
fn level_through(pairs: &[(&str, Value)], hertz: f64) -> f64 {
    level_moved(pairs, &[0.0; KNOB_COUNT], hertz)
}

/// The level in decibels of a quiet steady sine at some hertz through a Program EQ with its knobs moved by the Mod
/// Matrix, once it has settled, against the sine's own.
fn level_moved(pairs: &[(&str, Value)], moved: &[f64; KNOB_COUNT], hertz: f64) -> f64 {
    let mut eq = program_eq(pairs);
    eq.move_knobs(moved);
    let input: Vec<f64> = (0..SECOND).map(|place| sine(hertz, QUIET, place)).collect();
    let output: Vec<f64> = input.iter().map(|sample| eq.process(*sample)).collect();
    let before: f64 = input[HALF_SECOND..]
        .iter()
        .map(|sample| sample * sample)
        .sum();
    let after: f64 = output[HALF_SECOND..]
        .iter()
        .map(|sample| sample * sample)
        .sum();
    DECIBELS_A_POWER_DECADE * (after / before).log10()
}

/// Each boost and cut knob spreads its decibels over its turn: at half a turn it gives between a quarter and three
/// quarters of what the whole turn gives, where it is heard most.
#[test]
fn each_knob_spreads_its_decibels_over_its_turn() {
    let heard = [
        (names::LOW_BOOST, 20.0),
        (names::LOW_ATTEN, 20.0),
        (names::HIGH_BOOST, 8_000.0),
        (names::HIGH_ATTEN, 20_000.0),
    ];
    let (half, least, most) = (0.5, 0.25, 0.75);
    for (key, hertz) in heard {
        let whole = level_through(&[(key, FULL.into())], hertz);
        let halfway = level_through(&[(key, half.into())], hertz);
        let share = halfway / whole;
        assert!(
            share > least && share < most,
            "{key}: {halfway} dB of {whole} dB"
        );
    }
}

/// At its defaults the Program EQ leaves the level where it was across the band: every boost and cut at 0 and the
/// shelf at 20 kHz.
#[test]
fn the_program_eq_at_rest_is_flat() {
    let heard_hertz = [30.0, 100.0, 1_000.0, 5_000.0, 10_000.0, 16_000.0];
    let flat = 0.1;
    for hertz in heard_hertz {
        let level = level_through(&[], hertz);
        assert!(level.abs() < flat, "{hertz} Hz: {level} dB");
    }
}

/// The low boost lifts the lows under its step and leaves the middle alone; the low cut at the same step takes the
/// lows away; both together lift the deep lows and dip just above them, the bump and dip the circuit is known for.
#[test]
fn the_low_boost_and_cut_at_one_step_make_a_bump_and_a_dip() {
    let step = words::HZ_60;
    let deep = 30.0;
    let above = 300.0;
    let middle = 4_000.0;
    let boosted = [
        (names::LOW_FREQ, step.into()),
        (names::LOW_BOOST, FULL.into()),
    ];
    let cut = [
        (names::LOW_FREQ, step.into()),
        (names::LOW_ATTEN, FULL.into()),
    ];
    let both = [
        (names::LOW_FREQ, step.into()),
        (names::LOW_BOOST, FULL.into()),
        (names::LOW_ATTEN, FULL.into()),
    ];
    let (least_boost, least_cut, unmoved) = (10.0, -10.0, 0.5);
    assert!(level_through(&boosted, deep) > least_boost);
    assert!(level_through(&boosted, middle).abs() < unmoved);
    assert!(level_through(&cut, deep) < least_cut);
    assert!(level_through(&cut, middle).abs() < unmoved);
    let (bump, dip) = (level_through(&both, deep), level_through(&both, above));
    assert!(bump > 0.0, "the bump: {bump} dB");
    assert!(dip < 0.0, "the dip: {dip} dB");
}

/// The high boost peaks on its step, even at 16 kHz near the top of the band, and its Bandwidth widens the peak: from
/// its step to an octave under it, the broad peak falls less than the sharp one.
#[test]
fn the_high_boost_peaks_on_its_step_and_bandwidth_widens_it() {
    let steps = [(words::KHZ_4, 4_000.0), (words::KHZ_16, 16_000.0)];
    let off_peak = [0.7, 1.4];
    for (step, hertz) in steps {
        let pairs = [
            (names::HIGH_FREQ, step.into()),
            (names::HIGH_BOOST, FULL.into()),
            (names::BANDWIDTH, 0.0.into()),
        ];
        let peak = level_through(&pairs, hertz);
        for share in off_peak {
            let beside = level_through(&pairs, hertz * share);
            assert!(
                peak > beside,
                "{step}: {peak} dB on the step, {beside} dB at {share} of it"
            );
        }
    }
    let (step, hertz, octave_under) = (words::KHZ_8, 8_000.0, 4_000.0);
    let fall = |bandwidth: f64| {
        let pairs = [
            (names::HIGH_FREQ, step.into()),
            (names::HIGH_BOOST, FULL.into()),
            (names::BANDWIDTH, bandwidth.into()),
        ];
        level_through(&pairs, hertz) - level_through(&pairs, octave_under)
    };
    assert!(
        fall(FULL) < fall(0.0),
        "broad {} against sharp {}",
        fall(FULL),
        fall(0.0)
    );
}

/// The Mod Matrix sweeps the high boost's frequency between its steps: moved from 8 kHz a share of its turn that lands
/// on 9 kHz, the peak stands at 9 kHz, louder there than at either step beside it.
#[test]
fn the_mod_matrix_sweeps_a_frequency_between_its_steps() {
    let (step, between) = (8_000.0, 9_000.0);
    let (below, above) = (step, 10_000.0);
    let pairs = [
        (names::HIGH_FREQ, words::KHZ_8.into()),
        (names::HIGH_BOOST, FULL.into()),
        (names::BANDWIDTH, 0.0.into()),
    ];
    let steps = HIGH_STEPS;
    let mut moved = [0.0; KNOB_COUNT];
    moved[Knob::HighFreq.index()] = steps.place_of(between) - steps.place_of(step);
    let peak = level_moved(&pairs, &moved, between);
    for beside in [below, above] {
        let level = level_moved(&pairs, &moved, beside);
        assert!(peak > level, "{peak} dB at 9 kHz, {level} dB at {beside}");
    }
}

/// The high cut takes away the top over its shelf's step and leaves the middle.
#[test]
fn the_high_cut_takes_away_the_top_over_its_shelf() {
    let pairs = [
        (names::SHELF, words::KHZ_5.into()),
        (names::HIGH_ATTEN, FULL.into()),
    ];
    let (least_cut, unmoved) = (-6.0, 0.5);
    let (top, low) = (15_000.0, 200.0);
    assert!(level_through(&pairs, top) < least_cut);
    assert!(level_through(&pairs, low).abs() < unmoved);
}

/// The sharpest step from one sample to the next in some stretch of a sound: its largest second difference, each the
/// last sample less twice the middle one plus the first.
fn sharpest(sound: &[f64]) -> f64 {
    let samples_a_bend = 3;
    let (first, middle, last) = (0, 1, 2);
    let middle_weight = 2.0;
    sound
        .windows(samples_a_bend)
        .map(|three| (three[last] - middle_weight * three[middle] + three[first]).abs())
        .fold(0.0, f64::max)
}

/// The sharpest bend of a steady low tone through a Program EQ set by some pairs, once it has settled.
fn steady_bend(pairs: &[(&str, Value)], tone: &dyn Fn(usize) -> f64) -> f64 {
    let mut eq = program_eq(pairs);
    let sound: Vec<f64> = (0..HALF_SECOND)
        .map(|place| eq.process(tone(place)))
        .collect();
    sharpest(&sound[TENTH_SECOND..])
}

/// A knob moved all the way at once, by the Mod Matrix or by an edit that replaces the Program EQ, glides there: the
/// sound bends no more sharply as it moves than the steady low tone does at the louder of the knob's two places.
#[test]
fn a_knob_moved_at_once_glides_without_a_click() {
    let hertz = 100.0;
    let level = 0.25;
    let tone = |place: usize| sine(hertz, level, place);
    let settle = HALF_SECOND;
    let boosted = [(names::LOW_BOOST, Value::from(FULL))];
    let steady = steady_bend(&[], &tone).max(steady_bend(&boosted, &tone));
    let allowed = 1.2;
    let mut moved = program_eq(&[]);
    let mut edited = program_eq(&[]);
    for place in 0..settle {
        moved.process(tone(place));
        edited.process(tone(place));
    }
    let mut knobs = [0.0; KNOB_COUNT];
    knobs[Knob::LowBoost.index()] = FULL;
    moved.move_knobs(&knobs);
    let mut replacing = program_eq(&boosted);
    replacing.carry(&edited);
    for eq in [&mut moved, &mut replacing] {
        let sound: Vec<f64> = (settle..settle + TENTH_SECOND)
            .map(|place| eq.process(tone(place)))
            .collect();
        let bend = sharpest(&sound);
        assert!(bend < steady * allowed, "{bend} against a steady {steady}");
    }
}

/// Swept as fast as a modulator sweeps it, every knob together, the network stays bounded, and silence stays silent.
#[test]
fn the_program_eq_swept_stays_bounded_and_silence_stays_silent() {
    let sweep_hertz = 20.0;
    let tone_hertz = 1_000.0;
    let mut eq = program_eq(&[]);
    let loudest = 10.0;
    for place in 0..SECOND {
        let turn = (sine(sweep_hertz, 1.0, place) + 1.0) / 2.0;
        eq.move_knobs(&[turn; KNOB_COUNT]);
        let out = eq.process(sine(tone_hertz, 1.0, place));
        assert!(out.is_finite() && out.abs() < loudest, "{out} at {place}");
    }
    let mut quiet = program_eq(&[
        (names::LOW_BOOST, FULL.into()),
        (names::HIGH_BOOST, FULL.into()),
    ]);
    for _ in 0..TENTH_SECOND {
        assert_eq!(quiet.process(0.0), 0.0);
    }
}
