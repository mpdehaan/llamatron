// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's sound measured: a new one takes away only what lies outside hearing, each cut is 3 dB down at its
//! step and falls at its slope, Off passes everything, and an edit glides.

use llamatron_names::{frequency_words as words, spec};
use rmpv::Value;

use super::*;
use crate::dsp::testing::{sine, HALF_SECOND, RATE, SECOND, TENTH_SECOND};
use crate::dsp::DECIBELS_A_POWER_DECADE;

fn cut_filter(pairs: &[(&str, Value)]) -> CutFilter {
    let spec = Value::Map(
        pairs
            .iter()
            .map(|(key, value)| (Value::from(*key), value.clone()))
            .collect(),
    );
    CutFilter::compiled(&spec, RATE)
}

/// The level in decibels of a steady sine through a Cut Filter, once it has settled.
fn level_through(pairs: &[(&str, Value)], hertz: f64) -> f64 {
    let mut filter = cut_filter(pairs);
    let (mut before, mut after) = (0.0, 0.0);
    for place in 0..SECOND {
        let input = sine(hertz, 1.0, place);
        let out = filter.process(input);
        if place >= HALF_SECOND {
            before += input * input;
            after += out * out;
        }
    }
    DECIBELS_A_POWER_DECADE * (after / before).log10()
}

/// A new Cut Filter, its low cut at 20 Hz and its high cut at 20 kHz, leaves the band from 50 Hz to 15 kHz within a
/// fifth of a decibel.
#[test]
fn a_new_cut_filter_leaves_what_is_heard() {
    let heard = [50.0, 100.0, 1_000.0, 10_000.0, 15_000.0];
    let near = 0.2;
    for hertz in heard {
        let level = level_through(&[], hertz);
        assert!(level.abs() < near, "{hertz} Hz: {level} dB");
    }
}

/// Each cut is 3 dB down at its step, and an octave past it falls by about its slope: 12 dB an octave or 24.
#[test]
fn each_cut_is_three_decibels_down_at_its_step_and_falls_at_its_slope() {
    let half_power = -3.01;
    let (near, slope_near) = (0.1, 1.5);
    let (step, octave_under) = (80.0, 40.0);
    let slopes = [(words::DB_12, 12.0), (words::DB_24, 24.0)];
    for (slope, decibels) in slopes {
        let pairs = [
            (names::LOW_FREQ, Value::from(words::HZ_80)),
            (names::LOW_SLOPE, Value::from(slope)),
        ];
        assert!(
            (level_through(&pairs, step) - half_power).abs() < near,
            "{slope}"
        );
        let fall = level_through(&pairs, octave_under);
        assert!(
            (fall + decibels).abs() < slope_near,
            "{slope}: {fall} dB an octave under"
        );
    }
    let (high_step, octave_over) = (10_000.0, 20_000.0);
    let high = [(names::HIGH_FREQ, Value::from(words::KHZ_10))];
    let gentle_slope = 12.0;
    assert!((level_through(&high, high_step) - half_power).abs() < near);
    assert!(level_through(&high, octave_over) < -gentle_slope);
}

/// Both cuts Off pass every frequency untouched.
#[test]
fn both_cuts_off_pass_everything() {
    let pairs = [
        (names::LOW_FREQ, Value::from(spec::OFF)),
        (names::HIGH_FREQ, Value::from(spec::OFF)),
    ];
    let near = 1e-6;
    let heard = [20.0, 1_000.0, 20_000.0];
    for hertz in heard {
        assert!(level_through(&pairs, hertz).abs() < near, "{hertz} Hz");
    }
}

/// An edit that turns the low cut from Off to 120 Hz on a steady tone glides there: no sample jumps by more than the
/// tone's own steepest step.
#[test]
fn a_cut_turned_on_glides() {
    let (hertz, level) = (60.0, 0.5);
    let mut off = cut_filter(&[(names::LOW_FREQ, Value::from(spec::OFF))]);
    for place in 0..HALF_SECOND {
        off.process(sine(hertz, level, place));
    }
    let mut on = cut_filter(&[(names::LOW_FREQ, Value::from(words::HZ_120))]);
    on.carry(&off);
    let mut last = sine(hertz, level, HALF_SECOND - 1);
    let steady_step = sine(hertz, level, 1) - sine(hertz, level, 0);
    let allowed = 1.5;
    for place in HALF_SECOND..HALF_SECOND + TENTH_SECOND {
        let out = on.process(sine(hertz, level, place));
        assert!(
            (out - last).abs() < steady_step * allowed,
            "{out} after {last}"
        );
        last = out;
    }
}
