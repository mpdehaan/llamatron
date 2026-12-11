// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The held kick: a rounded triangle swept down, held flat, then falling faster and faster until it stops.

use super::circuit::{brought_down, faster, rounded_triangle, HeldFall, NOISE_GAIN};
use super::{length, DrumHitInputs, PhaseAccumulator};
use crate::dsp::{Biquad, Random, BUTTERWORTH_Q, HALF};

const LOWEST_HERTZ: f64 = 33.0;
const PITCH_SPAN: f64 = 2.3;
/// How far over its pitch it starts, in hertz, and how quickly it falls there.
const BEND_HERTZ: f64 = 235.0;
const QUICKEST_BEND: f64 = 0.0068;
const BEND_SPAN: f64 = 4.3;
const LONGEST_HOLD: f64 = 0.124;
const SHORTEST_FALL: f64 = 0.014;
const FALL_SPAN: f64 = 18.0;
const ROUNDING: f64 = 1.2;
/// The click's pulse and the filter it rings.
const CLICK_SECONDS: f64 = 0.001;
const CLICK_HERTZ: f64 = 3_700.0;
const CLICK_Q: f64 = 3.1;
const MOST_CLICK: f64 = 0.9;
const NOISE_HERTZ: f64 = 513.0;
const NOISE_FALL: f64 = 0.02;
const MOST_NOISE: f64 = 0.6;

// The circuit's times and levels are from model909's write-up of the 1983 machine's circuits (DMDaudio, MIT); the recipe is
// our own.
pub(super) fn held_kick(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let strike = faster(strike);
    let rate = strike.rate;
    let pitch = LOWEST_HERTZ * PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let bend = QUICKEST_BEND * BEND_SPAN.powf(strike.sweep);
    let fall = HeldFall {
        hold: LONGEST_HOLD * strike.shape,
        time: SHORTEST_FALL * FALL_SPAN.powf(strike.decay),
    };
    let mut click = Biquad::low_pass(CLICK_HERTZ, CLICK_Q, rate);
    let mut thud = Biquad::low_pass(NOISE_HERTZ, BUTTERWORTH_Q, rate);
    let hardness = HALF + HALF * strike.hardness;
    let click_level = MOST_CLICK * strike.color * hardness;
    let noise_level = MOST_NOISE * strike.color * hardness * NOISE_GAIN;
    let mut phase = PhaseAccumulator::new(rate);
    let mut body = Vec::new();
    for place in 0..length(fall.ends(), rate) {
        let t = place as f64 / rate;
        let hertz = pitch + BEND_HERTZ * strike.tuning * (-t / bend).exp();
        let pulse = if t < CLICK_SECONDS { click_level } else { 0.0 };
        let burst = noise.normal() * (-t / NOISE_FALL).exp() * noise_level;
        body.push(
            rounded_triangle(&mut phase, hertz, ROUNDING) * fall.level(t)
                + click.process(pulse)
                + thud.process(burst),
        );
    }
    brought_down(body)
}
