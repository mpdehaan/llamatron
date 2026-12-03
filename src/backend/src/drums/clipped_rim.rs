// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clipped rim: three struck tones into a pair of diodes, whose clipping is the crack, then a high-pass.

use super::circuit::{brought_down, faster};
use super::{length, Phase, Strike};
use crate::dsp::{Biquad, HALF};

/// Each tone's pitch as a multiple of the lowest, and how quickly it falls.
const TONES: [(f64, f64); 3] = [(1.0, 0.009), (2.227, 0.0047), (4.636, 0.0025)];
const LOWEST_HERTZ: f64 = 110.0;
const PITCH_SPAN: f64 = 4.0;
const SHORTEST_FACTOR: f64 = 0.4;
const DECAY_SPAN: f64 = 6.25;
/// How many of the longest tone's times the hit runs for.
const TIMES: f64 = 8.0;
const MOST_DROP: f64 = 0.15;
const DROP_SECONDS: f64 = 0.005;
const LEAST_PUSH: f64 = 4.0;
const PUSH_SPAN: f64 = 12.0;
const UPPER_LEAST: f64 = 1.2;
const KNEE: f64 = 0.6;
const LOW_HERTZ: f64 = 229.0;
const LOW_Q: f64 = 1.58;

// The circuit's times and levels are from model909's write-up of the 1983 machine's circuits (DMDaudio, MIT); the recipe is
// our own.
pub(super) fn clipped_rim(strike: &Strike) -> Vec<f64> {
    let strike = faster(strike);
    let rate = strike.rate;
    let tuned = LOWEST_HERTZ * PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let factor = SHORTEST_FACTOR * DECAY_SPAN.powf(strike.decay);
    let push = LEAST_PUSH + PUSH_SPAN.powf(strike.shape) * (HALF + HALF * strike.hardness);
    let mut phases = TONES.map(|_| Phase::new(rate));
    let mut low = Biquad::high_pass(LOW_HERTZ, LOW_Q, rate);
    let seconds = TONES[0].1 * factor * TIMES;
    let mut body = Vec::new();
    for place in 0..length(seconds, rate) {
        let t = place as f64 / rate;
        let drop = 1.0 - MOST_DROP * strike.sweep * (1.0 - (-t / DROP_SECONDS).exp());
        let mut mix = 0.0;
        for (number, (phase, (ratio, fall))) in phases.iter_mut().zip(TONES).enumerate() {
            let level = if number == 0 {
                1.0
            } else {
                UPPER_LEAST + strike.color
            };
            mix += phase.next(tuned * ratio * drop).sin() * (-t / (fall * factor)).exp() * level;
        }
        body.push(low.process(KNEE * (mix * push / KNEE).tanh()));
    }
    brought_down(body)
}
