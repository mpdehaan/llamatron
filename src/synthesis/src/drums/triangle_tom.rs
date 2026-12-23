// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The triangle tom: three rounded triangles locked together, nearly square as they begin, the lowest swelling in.

use super::circuit::{brought_down, faster, DiodeRounding, NOISE_GAIN};
use super::{length, DrumHitInputs, PhaseAccumulator};
use crate::dsp::knob_sweep::KnobSweep;
use crate::dsp::{Biquad, Random, BUTTERWORTH_Q, HALF};

const PITCH: KnobSweep = KnobSweep::from_span(60.0, 6.0);
const LOWER_RATIO: f64 = 0.67;
const UPPER_RATIO: f64 = 1.8;
const LOWER_LEVEL: f64 = 0.8;
const UPPER_LEVEL: f64 = 0.4;
const LOWER_SWELL: f64 = 0.028;
const LOWER_LONGER: f64 = 1.5;
const UPPER_SHORTER: f64 = 0.6;
const MOST_BEND: f64 = 0.6;
const BEND_SECONDS: f64 = 0.045;
const DROOP: f64 = 0.06;
const DROOP_SECONDS: f64 = 0.22;
const FALL: KnobSweep = KnobSweep::from_span(0.03, 9.0);
/// How many of its times the hit runs for.
const TIMES: f64 = 7.0;
const ROUNDING: f64 = 1.2;
const MOST_SQUARED: f64 = 8.0;
const SQUARED_SECONDS: f64 = 0.012;
const NOISE_HERTZ: f64 = 900.0;
const NOISE_FALL: f64 = 0.03;
const MOST_NOISE: f64 = 0.8;

// The circuit's times and levels are from model909's write-up of a drum circuit (DMDaudio, MIT); the recipe is
// our own.
pub(super) fn triangle_tom(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let strike = faster(strike);
    let rate = strike.rate;
    let pitch = PITCH.value(strike.pitch) * strike.tuning;
    let time = FALL.value(strike.decay);
    let noisy = MOST_NOISE * strike.color * (HALF + HALF * strike.hardness) * NOISE_GAIN;
    let mut lower = PhaseAccumulator::new(rate);
    let mut middle = PhaseAccumulator::new(rate);
    let mut upper = PhaseAccumulator::new(rate);
    let mut dull = Biquad::low_pass(NOISE_HERTZ, BUTTERWORTH_Q, rate);
    let mut body = Vec::new();
    for place in 0..length(time * TIMES, rate) {
        let t = place as f64 / rate;
        let hertz = pitch
            * (1.0
                + MOST_BEND * strike.sweep * (-t / BEND_SECONDS).exp()
                + DROOP * (-t / DROOP_SECONDS).exp());
        let push = ROUNDING + MOST_SQUARED * strike.shape * (-t / SQUARED_SECONDS).exp();
        let rounding = DiodeRounding::new(push);
        let swell = 1.0 - (-t / LOWER_SWELL).exp();
        let low = rounding.triangle(&mut lower, hertz * LOWER_RATIO)
            * swell
            * (-t / (time * LOWER_LONGER)).exp();
        let mid = rounding.triangle(&mut middle, hertz) * (-t / time).exp();
        let high = rounding.triangle(&mut upper, hertz * UPPER_RATIO)
            * (-t / (time * UPPER_SHORTER)).exp();
        let burst = dull.process(noise.normal() * (-t / NOISE_FALL).exp());
        body.push(mid + low * LOWER_LEVEL + high * UPPER_LEVEL + burst * noisy);
    }
    brought_down(body)
}
