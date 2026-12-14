// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gated snare: two rounded triangles bent by a set number of hertz, and noise that stops as a gate does.

use super::circuit::{brought_down, faster, rounded_triangle, HeldFall, NOISE_GAIN};
use super::{length, DrumHitInputs, PhaseAccumulator};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::{decibel_gain, Biquad, Random, HALF};

const LOWEST_HERTZ: f64 = 120.0;
const PITCH_SPAN: f64 = 3.0;
const UPPER_RATIO: f64 = 1.5;
const UPPER_DECIBELS: f64 = -8.7;
const MOST_BEND_HERTZ: f64 = 432.0;
const BEND_SECONDS: f64 = 0.005;
const LOWER_FALL: f64 = 0.024;
const UPPER_FALL: f64 = 0.021;
const ROUNDING: f64 = 1.2;
const NOISE_HOLD: f64 = 0.024;
const SHORTEST_NOISE: f64 = 0.05;
const NOISE_SPAN: f64 = 3.0;
/// How much of its length the noise's fall takes, as its time.
const FALL_SHARE: f64 = 0.68;
const DARKEST_HERTZ: f64 = 5_000.0;
const COLOR_SPAN: f64 = 2.4;
const NOISE_Q: f64 = 1.94;
const NOISE_LOW_HERTZ: f64 = 1_520.0;
const SNAP_SECONDS: f64 = 0.002;
const SNAP_HERTZ: f64 = 4_050.0;
const SNAP_Q: f64 = 0.7;
const TONES_LEVEL: f64 = 1.4;
const NOISE_LEVEL: f64 = 0.5;

// The circuit's times and levels are from model909's write-up of the 1983 machine's circuits (DMDaudio, MIT); the recipe is
// our own.
pub(super) fn gated_snare(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let strike = faster(strike);
    let rate = strike.rate;
    let pitch = LOWEST_HERTZ * PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let upper_level = decibel_gain(UPPER_DECIBELS);
    let rattles_for = SHORTEST_NOISE * NOISE_SPAN.powf(strike.decay * 2.0);
    let fall = HeldFall { hold: NOISE_HOLD, time: rattles_for * FALL_SHARE };
    let top = DARKEST_HERTZ * COLOR_SPAN.powf(strike.color);
    let mut bright = Biquad::low_pass(top, NOISE_Q, rate);
    let mut thin = OnePoleHighpass::new(NOISE_LOW_HERTZ, rate);
    let mut snap = Biquad::high_pass(SNAP_HERTZ, SNAP_Q, rate);
    let (mut lower, mut upper) = (PhaseAccumulator::new(rate), PhaseAccumulator::new(rate));
    let noisy = NOISE_LEVEL * strike.shape * (HALF + HALF * strike.hardness) * NOISE_GAIN;
    let toned = TONES_LEVEL * (1.0 - strike.shape);
    let mut body = Vec::new();
    for place in 0..length(fall.ends(), rate) {
        let t = place as f64 / rate;
        let bend = MOST_BEND_HERTZ * strike.sweep * (-t / BEND_SECONDS).exp();
        let tones = rounded_triangle(&mut lower, pitch + bend, ROUNDING) * (-t / LOWER_FALL).exp()
            + rounded_triangle(&mut upper, (pitch + bend) * UPPER_RATIO, ROUNDING)
                * (-t / UPPER_FALL).exp()
                * upper_level;
        let drawn = noise.normal();
        let rattle = thin.process(bright.process(drawn)) * fall.level(t);
        let burst = if t < SNAP_SECONDS { drawn } else { 0.0 };
        body.push(tones * toned + (rattle + snap.process(burst)) * noisy);
    }
    brought_down(body)
}
