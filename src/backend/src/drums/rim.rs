// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rim shot: a short, bright resonance.

use super::{click, clip, length, Phase, Strike, T60};
use crate::dsp::HALF;

/// The rim shot's voicing: its pitch from its lowest to its highest in hertz; its shortest length factor and Decay's
/// span; its length, as a share of the factor; how far Sweep drops its pitch and how quickly; its two tones' ratio and
/// decays; Color's trade between them; its click, part fixed and part by velocity; and its most drive.
const RIM_LOWEST_HERTZ: f64 = 250.0;
const RIM_HIGHEST_HERTZ: f64 = 900.0;
const RIM_SHORTEST_FACTOR: f64 = 0.4;
const RIM_DECAY_SPAN: f64 = 10.0;
const RIM_LENGTH: f64 = 0.05;
const RIM_MOST_DROP: f64 = 0.15;
const RIM_DROP_SECONDS: f64 = 0.005;
const RIM_UPPER_RATIO: f64 = 3.66;
const RIM_LOWER_DECAY: f64 = 0.025;
const RIM_UPPER_DECAY: f64 = 0.012;
const RIM_UPPER_LEAST: f64 = 0.3;
const RIM_UPPER_COLOR: f64 = 0.7;
const RIM_CLICK_LEVEL: f64 = 0.4;
const RIM_CLICK_VELOCITY: f64 = 0.4;
const RIM_MOST_DRIVE: f64 = 11.0;

/// The rim shot: two short sine tones in a clashing ratio, a click and drive.
pub(super) fn rim(strike: &Strike) -> Vec<f64> {
    let rate = strike.rate;
    let frequency = RIM_LOWEST_HERTZ
        * (RIM_HIGHEST_HERTZ / RIM_LOWEST_HERTZ).powf(strike.pitch)
        * strike.tuning;
    let factor = RIM_SHORTEST_FACTOR * RIM_DECAY_SPAN.powf(strike.decay);
    let (mut low, mut high) = (Phase::new(rate), Phase::new(rate));
    let mut body: Vec<f64> = (0..length(RIM_LENGTH * factor, rate))
        .map(|place| {
            let t = place as f64 / rate;
            let drop = 1.0 - RIM_MOST_DROP * strike.sweep * (1.0 - (-t / RIM_DROP_SECONDS).exp());
            let lower =
                low.next(frequency * drop).sin() * (-T60 * t / (RIM_LOWER_DECAY * factor)).exp();
            let upper = high.next(frequency * RIM_UPPER_RATIO * drop).sin()
                * (-T60 * t / (RIM_UPPER_DECAY * factor)).exp();
            lower * (1.0 - strike.color * HALF)
                + upper * (RIM_UPPER_LEAST + RIM_UPPER_COLOR * strike.color)
        })
        .collect();
    click(
        &mut body,
        rate,
        RIM_CLICK_LEVEL + RIM_CLICK_VELOCITY * strike.hardness,
    );
    clip(&mut body, 1.0 + RIM_MOST_DRIVE * strike.shape);
    body
}
