// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ's sound measured: flat at rest, both ends tipped by the Tilt and the pivot left alone, the pivot moved
//! by its steps and by the Mod Matrix, and a Tilt that glides.

use llamatron_names::frequency_words as words;
use rmpv::Value;

use super::*;
use crate::dsp::testing::{sine, HALF_SECOND, RATE, SECOND, TENTH_SECOND};
use crate::dsp::DECIBELS_A_POWER_DECADE;
use crate::parts::effects::knobs::{Knob, KNOB_COUNT};

/// The Tilt as the set file writes it, in half decibels: +6 dB, the most.
const MOST_LIFT: i64 = 12;

fn tilt_eq(pairs: &[(&str, Value)]) -> TiltEq {
    let spec = Value::Map(
        pairs
            .iter()
            .map(|(key, value)| (Value::from(*key), value.clone()))
            .collect(),
    );
    TiltEq::compiled(&spec, RATE)
}

/// The level in decibels of a steady sine through a Tilt EQ with its knobs moved, once it has settled.
fn level_moved(pairs: &[(&str, Value)], moved: &[f64; KNOB_COUNT], hertz: f64) -> f64 {
    let mut eq = tilt_eq(pairs);
    eq.move_knobs(moved);
    let (mut before, mut after) = (0.0, 0.0);
    for place in 0..SECOND {
        let input = sine(hertz, 1.0, place);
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

/// At rest the Tilt EQ is flat; a Tilt of +6 dB lifts the top by nearly 6 dB and lowers the bottom by as much, and the
/// pivot stays where it was.
#[test]
fn the_tilt_tips_both_ends_around_the_pivot() {
    let (bottom, pivot, top) = (20.0, 1_000.0, 20_000.0);
    let near = 0.05;
    for hertz in [bottom, pivot, top] {
        assert!(level_through(&[], hertz).abs() < near, "{hertz} Hz at rest");
    }
    let tipped = [(names::TILT, Value::from(MOST_LIFT))];
    let (most, nearly) = (6.0, 1.0);
    assert!(level_through(&tipped, pivot).abs() < near);
    assert!(level_through(&tipped, top) > most - nearly);
    assert!(level_through(&tipped, bottom) < -(most - nearly));
}

/// The pivot moves with its step, and the Mod Matrix sweeps it between steps: at a pivot of 250 Hz, 250 Hz is left
/// alone and 1 kHz is lifted; swept up to 1 kHz, 1 kHz is left alone.
#[test]
fn the_pivot_moves_by_its_step_and_by_the_mod_matrix() {
    let (low, middle) = (250.0, 1_000.0);
    let near = 0.05;
    let low_pivot = [
        (names::TILT, Value::from(MOST_LIFT)),
        (names::PIVOT, Value::from(words::HZ_250)),
    ];
    assert!(level_through(&low_pivot, low).abs() < near);
    assert!(level_through(&low_pivot, middle) > near);
    let mut moved = [0.0; KNOB_COUNT];
    moved[Knob::Pivot.index()] = PIVOT_STEPS.place_of(middle) - PIVOT_STEPS.place_of(low);
    assert!(level_moved(&low_pivot, &moved, middle).abs() < near);
}

/// A Tilt moved all the way at once glides there: a steady low tone, which the darkest Tilt makes up to twice as loud,
/// changes from one sample to the next by little more than the loudest tone does.
#[test]
fn a_tilt_moved_at_once_glides() {
    let (hertz, level) = (100.0, 0.5);
    let loudest = 2.0;
    let mut eq = tilt_eq(&[]);
    for place in 0..HALF_SECOND {
        eq.process(sine(hertz, level, place));
    }
    let mut moved = [0.0; KNOB_COUNT];
    moved[Knob::Tilt.index()] = -1.0;
    eq.move_knobs(&moved);
    let mut last = eq.process(sine(hertz, level, HALF_SECOND));
    let steady_step = (sine(hertz, level, 1) - sine(hertz, level, 0)) * loudest;
    let allowed = 1.2;
    for place in HALF_SECOND + 1..HALF_SECOND + TENTH_SECOND {
        let out = eq.process(sine(hertz, level, place));
        assert!(
            (out - last).abs() < steady_step * allowed,
            "{out} after {last}"
        );
        last = out;
    }
}
