// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's sound measured: at its defaults the tone control's shelves follow the circuit across the band, the
//! firm slope is steeper, its frequencies step and sweep, and a changed slope glides.

use llamatron_names::frequency_words as words;
use rmpv::Value;

use super::gentle::{circuit_power, End};
use super::*;
use crate::dsp::testing::{sine, HALF_SECOND, RATE, SECOND, TENTH_SECOND};
use crate::dsp::{DECIBELS_A_DECADE, DECIBELS_A_POWER_DECADE, DECIBEL_BASE};
use crate::parts::effects::knobs::{Knob, KNOB_COUNT};

/// Where the default shelves turn over, in hertz.
const LOW_TURNOVER_HERTZ: f64 = 100.0;
const HIGH_TURNOVER_HERTZ: f64 = 10_000.0;
/// The levels each shelf is set to, in decibels, and where the high's and the low's are heard, in hertz.
const SHELF_DECIBELS: [f64; 4] = [15.0, 6.0, -6.0, -15.0];
const HIGH_HEARD_HERTZ: [f64; 6] = [200.0, 2_000.0, 5_000.0, 10_000.0, 15_000.0, 20_000.0];
const LOW_HEARD_HERTZ: [f64; 4] = [30.0, 100.0, 400.0, 2_000.0];

fn shelf_eq(pairs: &[(&str, Value)]) -> ShelfEq {
    let spec = Value::Map(
        pairs
            .iter()
            .map(|(key, value)| (Value::from(*key), value.clone()))
            .collect(),
    );
    ShelfEq::compiled(&spec, RATE)
}

/// A gain as the set file writes it, in steps of half a decibel.
fn steps_of(decibels: f64) -> Value {
    Value::from((decibels * STEPS_A_DECIBEL as f64).round() as i64)
}

/// The level in decibels of a steady sine through a Shelf EQ with its knobs moved, once it has settled.
fn level_moved(pairs: &[(&str, Value)], moved: &[f64; KNOB_COUNT], hertz: f64) -> f64 {
    let mut eq = shelf_eq(pairs);
    eq.move_knobs(moved);
    let level = 0.5;
    let (mut before, mut after) = (0.0, 0.0);
    for place in 0..SECOND {
        let input = sine(hertz, level, place);
        let out = eq.process(input);
        if place >= HALF_SECOND {
            before += input * input;
            after += out * out;
        }
    }
    DECIBELS_A_POWER_DECADE * (after / before).log10()
}

fn level_through(pairs: &[(&str, Value)], hertz: f64) -> f64 {
    level_moved(pairs, &[0.0; KNOB_COUNT], hertz)
}

/// The circuit's own level in decibels at some hertz, one end lifted or cut, its cut's turnover moved by its gain.
fn circuit_level(decibels: f64, hertz: f64, turnover: f64, end: End) -> f64 {
    let gain = DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE);
    let cutoff = match (gain < 1.0, end) {
        (false, _) => turnover,
        (true, End::Under) => turnover / gain,
        (true, End::Over) => turnover * gain,
    };
    DECIBELS_A_POWER_DECADE * circuit_power(hertz, gain, cutoff, end).log10()
}

/// At its defaults the Shelf EQ leaves the sound as it is, and its gentle shelves follow the tone control circuit's own
/// level across the band, to within a third of a decibel at their deepest, lifting or cutting either end, even near the
/// top of the band.
#[test]
fn the_gentle_shelves_follow_the_circuits_level_to_the_top_of_the_band() {
    let middle = 1_000.0;
    let unchanged = 0.01;
    assert!(level_through(&[], middle).abs() < unchanged);
    let near = 0.35;
    for decibels in SHELF_DECIBELS {
        for hertz in HIGH_HEARD_HERTZ {
            let circuit = circuit_level(decibels, hertz, HIGH_TURNOVER_HERTZ, End::Over);
            let heard = level_through(&[(names::HIGH_GAIN, steps_of(decibels))], hertz);
            assert!(
                (heard - circuit).abs() < near,
                "high {decibels} at {hertz}: {heard} against {circuit}"
            );
        }
        for hertz in LOW_HEARD_HERTZ {
            let circuit = circuit_level(decibels, hertz, LOW_TURNOVER_HERTZ, End::Under);
            let heard = level_through(&[(names::LOW_GAIN, steps_of(decibels))], hertz);
            assert!(
                (heard - circuit).abs() < near,
                "low {decibels} at {hertz}: {heard} against {circuit}"
            );
        }
    }
}

/// The firm slope reaches its full lift sooner: an octave under the low shelf's turnover it lifts more than the gentle
/// slope does, and both reach about the full lift far under it.
#[test]
fn the_firm_slope_is_steeper_than_the_gentle() {
    let lift = 12.0;
    let (octave_under, far_under) = (50.0, 20.0);
    let gentle = [(names::LOW_GAIN, steps_of(lift))];
    let firm = [
        (names::LOW_GAIN, steps_of(lift)),
        (names::LOW_SLOPE, Value::from(words::DB_12)),
    ];
    assert!(level_through(&firm, octave_under) > level_through(&gentle, octave_under));
    let nearly = 1.5;
    assert!((level_through(&firm, far_under) - lift).abs() < nearly);
}

/// The low shelf's frequency steps, and the Mod Matrix sweeps it: at 300 Hz a lift reaches 200 Hz more than at 100 Hz,
/// and a 100 Hz shelf swept up to 300 Hz lifts 200 Hz as the 300 Hz step does.
#[test]
fn the_shelf_frequency_steps_and_sweeps() {
    let lift = 12.0;
    let heard = 200.0;
    let (from, to) = (100.0, 300.0);
    let at_100 = [(names::LOW_GAIN, steps_of(lift))];
    let at_300 = [
        (names::LOW_GAIN, steps_of(lift)),
        (names::LOW_FREQ, Value::from(words::HZ_300)),
    ];
    let stepped = level_through(&at_300, heard);
    assert!(stepped > level_through(&at_100, heard));
    let mut moved = [0.0; KNOB_COUNT];
    moved[Knob::LowFreq.index()] = LOW_STEPS.place_of(to) - LOW_STEPS.place_of(from);
    let swept = level_moved(&at_100, &moved, heard);
    let near = 0.05;
    assert!((swept - stepped).abs() < near, "{swept} against {stepped}");
}

/// A slope changed by an edit glides: a steady low tone through a lifted shelf changes from one sample to the next by
/// little more than the tone itself does.
#[test]
fn a_changed_slope_glides() {
    let (hertz, level, lift) = (40.0, 0.25, 12.0);
    let gentle = [(names::LOW_GAIN, steps_of(lift))];
    let firm = [
        (names::LOW_GAIN, steps_of(lift)),
        (names::LOW_SLOPE, Value::from(words::DB_12)),
    ];
    let mut old = shelf_eq(&gentle);
    let mut last = 0.0;
    for place in 0..HALF_SECOND {
        last = old.process(sine(hertz, level, place));
    }
    let mut new = shelf_eq(&firm);
    new.carry(&old);
    let loudest = DECIBEL_BASE.powf(lift / DECIBELS_A_DECADE);
    let steady_step = (sine(hertz, level, 1) - sine(hertz, level, 0)) * loudest;
    let allowed = 1.5;
    for place in HALF_SECOND..HALF_SECOND + TENTH_SECOND {
        let out = new.process(sine(hertz, level, place));
        assert!(
            (out - last).abs() < steady_step * allowed,
            "{out} after {last}"
        );
        last = out;
    }
}
