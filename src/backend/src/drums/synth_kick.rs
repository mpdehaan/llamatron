// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The synth kick: an oscillator swept down through its own envelope.

use super::{clip, length, Phase, Strike, HALF, HIGHEST_SHARE, SQUARED, T60, TWICE};
use crate::dsp::{Biquad, BUTTERWORTH_Q, OCTAVE};

/// The synth kick's voicing: its pitch from its lowest to its highest in hertz; its shortest decay and Decay's span; the
/// octaves its pitch falls at full Sweep, over a time from its quickest to its span; how far Shape bends its decay, up to
/// half of Shape; its low pass's top, and its lowest as a multiple of the pitch and in hertz, moved every so many samples;
/// its level, part fixed and part by velocity; and the most drive past half of Shape.
const SYNTH_KICK_LOWEST_HERTZ: f64 = 30.0;
const SYNTH_KICK_HIGHEST_HERTZ: f64 = 200.0;
const SYNTH_KICK_SHORTEST_DECAY: f64 = 0.04;
const SYNTH_KICK_DECAY_SPAN: f64 = 50.0;
const SYNTH_KICK_FALL_OCTAVES: f64 = 5.0;
const SYNTH_KICK_QUICKEST_FALL: f64 = 0.005;
const SYNTH_KICK_FALL_TIME_SPAN: f64 = 0.075;
const SYNTH_KICK_MOST_BEND: f64 = 0.6;
const SYNTH_KICK_LOW_PASS_TOP_HERTZ: f64 = 4000.0;
const SYNTH_KICK_LOW_PASS_PITCHES: f64 = 4.0;
const SYNTH_KICK_LOW_PASS_LOWEST_HERTZ: f64 = 300.0;
const SYNTH_KICK_LOW_PASS_EVERY: usize = 64;
const SYNTH_KICK_FIXED_LEVEL: f64 = 0.8;
const SYNTH_KICK_VELOCITY_LEVEL: f64 = 0.2;
const SYNTH_KICK_MOST_DRIVE: f64 = 9.0;

/// The synth kick: a morphing wave whose pitch falls by octaves through a low pass that falls with it.
pub(super) fn synth_kick(strike: &Strike) -> Vec<f64> {
    let rate = strike.rate;
    let f0 = SYNTH_KICK_LOWEST_HERTZ
        * (SYNTH_KICK_HIGHEST_HERTZ / SYNTH_KICK_LOWEST_HERTZ).powf(strike.pitch)
        * strike.tuning;
    let decay = SYNTH_KICK_SHORTEST_DECAY * SYNTH_KICK_DECAY_SPAN.powf(strike.decay);
    let octaves = SYNTH_KICK_FALL_OCTAVES * strike.sweep;
    let tau = SYNTH_KICK_QUICKEST_FALL + SYNTH_KICK_FALL_TIME_SPAN * strike.sweep.powi(SQUARED);
    let curve = 1.0 - SYNTH_KICK_MOST_BEND * (strike.shape / HALF).min(1.0);
    let lowest = (SYNTH_KICK_LOW_PASS_PITCHES * f0).max(SYNTH_KICK_LOW_PASS_LOWEST_HERTZ);
    let mut phase = Phase::new(rate);
    let mut filter = Biquad::low_pass(SYNTH_KICK_LOW_PASS_TOP_HERTZ, BUTTERWORTH_Q, rate);
    let mut body = Vec::with_capacity(length(decay, rate));
    for place in 0..length(decay, rate) {
        let t = place as f64 / rate;
        let frequency = f0 * OCTAVE.powf(octaves * (-t / tau).exp());
        let angle = phase.next(frequency);
        if place % SYNTH_KICK_LOW_PASS_EVERY == 0 {
            // The low pass falls with the pitch envelope, its coefficients moved every 64 samples, its state kept.
            let cutoff = lowest + (SYNTH_KICK_LOW_PASS_TOP_HERTZ - lowest) * (-t / tau).exp();
            let moved = Biquad::low_pass(cutoff, BUTTERWORTH_Q, rate);
            filter = Biquad {
                s1: filter.s1,
                s2: filter.s2,
                ..moved
            };
        }
        let wave =
            morphed(angle, frequency, strike.color, rate) * (-T60 * t / decay).exp().powf(curve);
        body.push(
            filter.process(wave)
                * (SYNTH_KICK_FIXED_LEVEL + SYNTH_KICK_VELOCITY_LEVEL * strike.hardness),
        );
    }
    clip(
        &mut body,
        1.0 + SYNTH_KICK_MOST_DRIVE * ((strike.shape - HALF) / HALF).max(0.0),
    );
    body
}

/// The odd harmonics a morphing wave adds.
const MORPHED_HARMONICS: [f64; 6] = [3.0, 5.0, 7.0, 9.0, 11.0, 13.0];
/// The top under which a morphing wave adds its harmonics, in hertz.
const MORPHED_TOP_HERTZ: f64 = 8000.0;
/// The step between odd numbers, by which the harmonics' signs alternate.
const ODD_STEP: i64 = 2;

/// A wave morphing from a sine at Color 0 through a triangle to a square at full Color, of odd harmonics under 8 kHz,
/// Color's first half reaching the triangle and its second the square.
fn morphed(angle: f64, frequency: f64, color: f64, rate: f64) -> f64 {
    let mut wave = angle.sin();
    if color <= 0.0 {
        return wave;
    }
    for number in MORPHED_HARMONICS {
        if frequency * number >= MORPHED_TOP_HERTZ.min(rate * HIGHEST_SHARE) {
            break;
        }
        let sign = if ((number as i64 - 1) / ODD_STEP) % ODD_STEP == 0 {
            1.0
        } else {
            -1.0
        };
        let triangle = sign / (number * number);
        let weight = triangle * (color * TWICE).min(1.0)
            + (1.0 / number - triangle) * (color * TWICE - 1.0).max(0.0);
        wave += weight * (number * angle).sin();
    }
    wave
}
