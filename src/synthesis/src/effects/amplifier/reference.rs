// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Amplifier's tests play: a tone that dies away, and the level in volts that a hard chord comes in at.

use std::f64::consts::TAU;

use crate::dsp::testing::{RATE, SECOND};
use crate::dsp::volts::VOLTS_A_SAMPLE;

/// The tone's frequency, how many partials it has, each as loud as its number is low, how long it takes to fall to 1/e
/// of its level, and its loudest stretch, its first, in seconds.
const REFERENCE_HERTZ: f64 = 196.0;
const PARTIALS: usize = 5;
const FALL_SECONDS: f64 = 1.0;
const LOUDEST_SECONDS: f64 = 0.4;
/// The root mean square that a guitar's hard chord comes in at.
pub(super) const HARD_CHORD_VOLTS: f64 = 0.14;

/// The tone as samples whose loudest stretch is at some volts.
pub(super) fn reference(volts: f64, seconds: f64) -> Vec<f64> {
    let samples = |seconds: f64| (seconds * SECOND as f64) as usize;
    let tone = |place: usize| {
        let time = place as f64 / RATE;
        let partial = |n: usize| (TAU * REFERENCE_HERTZ * n as f64 * time).sin() / n as f64;
        (1..=PARTIALS).map(partial).sum::<f64>() * (-time / FALL_SECONDS).exp()
    };
    let played: Vec<f64> = (0..samples(seconds)).map(tone).collect();
    let loudest = &played[..samples(LOUDEST_SECONDS)];
    let power = loudest.iter().map(|sample| sample * sample).sum::<f64>() / loudest.len() as f64;
    let scale = volts / VOLTS_A_SAMPLE / power.sqrt();
    played.iter().map(|sample| sample * scale).collect()
}
