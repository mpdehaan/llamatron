// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The cowbell: two squares through a band pass.

use super::{clip, length, DrumHitInputs, PhaseAccumulator, HIGHEST_SHARE, T60};
use crate::dsp::{self, band_pass_pair, Biquad, BUTTERWORTH_Q};

/// The cowbell's voicing: its pitch from its lowest to its highest in hertz; its shortest decay and Decay's span; Sweep's
/// bump and its time; its two squares' ratio; the band's center as a multiple of the pitch, and its width; the held
/// floor's least and Shape's span, and the quick part's decay; the low pass's top, how far Color lowers it, and its
/// lowest; the level, part fixed and part by velocity; and Color's drive.
const COWBELL_LOWEST_HERTZ: f64 = 300.0;
const COWBELL_HIGHEST_HERTZ: f64 = 1100.0;
const COWBELL_SHORTEST_DECAY: f64 = 0.1;
const COWBELL_DECAY_SPAN: f64 = 12.0;
const COWBELL_BUMP: f64 = 0.3;
const COWBELL_BUMP_SECONDS: f64 = 0.006;
const COWBELL_RATIO: f64 = 1.48;
const COWBELL_BAND_PITCHES: f64 = 2.6;
const COWBELL_BAND_Q: f64 = 3.0;
const COWBELL_LEAST_FLOOR: f64 = 0.2;
const COWBELL_FLOOR_SPAN: f64 = 0.6;
const COWBELL_QUICK_DECAY: f64 = 0.03;
const COWBELL_LOW_PASS_HERTZ: f64 = 4000.0;
const COWBELL_COLOR_LOWERING: f64 = 2500.0;
const COWBELL_LOWEST_LOW_PASS: f64 = 20.0;
const COWBELL_FIXED_LEVEL: f64 = 0.7;
const COWBELL_VELOCITY_LEVEL: f64 = 0.3;
const COWBELL_COLOR_DRIVE: f64 = 2.0;

/// The cowbell: two squares in a clashing ratio through a band pass, a quick fall over a held floor, and a low pass.
pub(super) fn cowbell(strike: &DrumHitInputs) -> Vec<f64> {
    let rate = strike.rate;
    let frequency = COWBELL_LOWEST_HERTZ
        * (COWBELL_HIGHEST_HERTZ / COWBELL_LOWEST_HERTZ).powf(strike.pitch)
        * strike.tuning;
    let decay = COWBELL_SHORTEST_DECAY * COWBELL_DECAY_SPAN.powf(strike.decay);
    let (mut low, mut high) = (PhaseAccumulator::new(rate), PhaseAccumulator::new(rate));
    let mut squares: Vec<f64> = (0..length(decay, rate))
        .map(|place| {
            let bump = 1.0
                + COWBELL_BUMP
                    * strike.sweep
                    * (-(place as f64 / rate) / COWBELL_BUMP_SECONDS).exp();
            low.next(frequency * bump).sin().signum()
                + high.next(frequency * COWBELL_RATIO * bump).sin().signum()
        })
        .collect();
    let [first, second] = band_pass_pair(
        (COWBELL_BAND_PITCHES * frequency).min(rate * HIGHEST_SHARE),
        COWBELL_BAND_Q,
        rate,
    );
    dsp::filtered(&mut [first, second], &mut squares);
    let floor = COWBELL_LEAST_FLOOR + COWBELL_FLOOR_SPAN * strike.shape;
    for (place, sample) in squares.iter_mut().enumerate() {
        let t = place as f64 / rate;
        *sample *= (1.0 - floor) * (-T60 * t / COWBELL_QUICK_DECAY).exp()
            + floor * (-T60 * t / decay).exp();
    }
    let low_pass = (COWBELL_LOW_PASS_HERTZ - COWBELL_COLOR_LOWERING * strike.color)
        .max(COWBELL_LOWEST_LOW_PASS);
    dsp::filtered(&mut [Biquad::low_pass(low_pass, BUTTERWORTH_Q, rate)], &mut squares);
    for sample in squares.iter_mut() {
        *sample *= COWBELL_FIXED_LEVEL + COWBELL_VELOCITY_LEVEL * strike.hardness;
    }
    clip(&mut squares, 1.0 + COWBELL_COLOR_DRIVE * strike.color);
    squares
}
