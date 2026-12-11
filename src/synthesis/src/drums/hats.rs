// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hats: six clashing squares through band and high passes.

use std::f64::consts::TAU;

use super::{length, DrumHitInputs, HIGHEST_SHARE, T60};
use crate::dsp::{self, band_pass_pair, Biquad, Random, BUTTERWORTH_Q};

/// The hats' voicing: their pitches' lowest scale and Pitch's span; their shortest decay and Decay's span; the noise's
/// level where Color leaves the squares; the band's highest center, how far Sweep lowers it, and its width from its
/// narrowest by Shape's span; the high pass's corner and its share of the rate; Shape's gap's start, end and depth; the
/// rise; and the level, part fixed and part by velocity.
const HATS_LOWEST_SCALE: f64 = 0.5;
const HATS_PITCH_SPAN: f64 = 4.0;
const HATS_SHORTEST_DECAY: f64 = 0.015;
const HATS_DECAY_SPAN: f64 = 100.0;
const HATS_NOISE_LEVEL: f64 = 0.4;
const HATS_BAND_HERTZ: f64 = 8000.0;
const HATS_SWEEP_LOWERING: f64 = 0.3;
const HATS_NARROWEST_Q: f64 = 1.5;
const HATS_Q_SPAN: f64 = 2.5;
const HATS_HIGH_PASS_HERTZ: f64 = 6000.0;
const HATS_HIGH_PASS_SHARE: f64 = 0.4;
const HATS_GAP_FROM: f64 = 0.002;
const HATS_GAP_TO: f64 = 0.006;
const HATS_GAP_DEPTH: f64 = 0.75;
const HATS_RISE_SECONDS: f64 = 0.0005;
const HATS_FIXED_LEVEL: f64 = 0.7;
const HATS_VELOCITY_LEVEL: f64 = 0.3;

/// The six squares' pitches, in hertz, clashing as the classic metal source's do.
const HAT_PITCHES: [f64; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

/// The hats: six clashing squares and noise, band-passed and high-passed, Shape opening a gap at their start.
pub(super) fn hats(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let scale = HATS_LOWEST_SCALE * HATS_PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let decay = HATS_SHORTEST_DECAY * HATS_DECAY_SPAN.powf(strike.decay);
    let count = length(decay, rate);
    // Six squares in clashing ratios, naive and so a little aliased, as the digital edge of the classic circuit has it.
    let mut source: Vec<f64> = (0..count)
        .map(|place| {
            let t = place as f64 / rate;
            let metal: f64 = HAT_PITCHES
                .iter()
                .map(|pitch| (TAU * pitch * scale * t).sin().signum())
                .sum::<f64>()
                / HAT_PITCHES.len() as f64;
            metal * strike.color + noise.normal() * HATS_NOISE_LEVEL * (1.0 - strike.color)
        })
        .collect();
    let center =
        (HATS_BAND_HERTZ * (1.0 - HATS_SWEEP_LOWERING * strike.sweep)).min(rate * HIGHEST_SHARE);
    let band = band_pass_pair(center, HATS_NARROWEST_Q + HATS_Q_SPAN * strike.shape, rate);
    let [first, second] = band;
    dsp::filtered(
        &mut [
            first,
            second,
            Biquad::high_pass(
                HATS_HIGH_PASS_HERTZ.min(rate * HATS_HIGH_PASS_SHARE),
                BUTTERWORTH_Q,
                rate,
            ),
        ],
        &mut source,
    );
    for (place, sample) in source.iter_mut().enumerate() {
        let t = place as f64 / rate;
        let gap = if t > HATS_GAP_FROM && t < HATS_GAP_TO {
            1.0 - HATS_GAP_DEPTH * strike.shape
        } else {
            1.0
        };
        *sample *= (t / HATS_RISE_SECONDS).min(1.0)
            * (-T60 * t / decay).exp()
            * gap
            * (HATS_FIXED_LEVEL + HATS_VELOCITY_LEVEL * strike.hardness);
    }
    source
}
