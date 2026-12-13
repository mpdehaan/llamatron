// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hard kick: a held, driven sine with a tick and a breath of noise.

use super::{clip, length, noise_burst, DrumHitInputs, NoiseBurst, PhaseAccumulator, T60};
use crate::dsp::{Random, HALF, SQUARED};

/// The hard kick's voicing: its pitch from its lowest to its highest in hertz; its shortest decay and Decay's span; the
/// longest it holds at full Shape; how far its pitch drops at full Sweep along a curve, over a time from its quickest to
/// its span; its tick's length; its noise's least level and Color's share, decay and center; and its drive.
const HARD_KICK_LOWEST_HERTZ: f64 = 35.0;
const HARD_KICK_HIGHEST_HERTZ: f64 = 200.0;
const HARD_KICK_SHORTEST_DECAY: f64 = 0.06;
const HARD_KICK_DECAY_SPAN: f64 = 30.0;
const HARD_KICK_LONGEST_HOLD: f64 = 0.15;
const HARD_KICK_MOST_DROP: f64 = 12.0;
const HARD_KICK_DROP_CURVE: f64 = 1.5;
const HARD_KICK_QUICKEST_DROP: f64 = 0.004;
const HARD_KICK_DROP_TIME_SPAN: f64 = 0.04;
const HARD_KICK_TICK_SECONDS: f64 = 0.0003;
const HARD_KICK_NOISE_LEVEL: f64 = 0.06;
const HARD_KICK_NOISE_COLOR: f64 = 0.2;
const HARD_KICK_NOISE_DECAY: f64 = 0.01;
const HARD_KICK_NOISE_HERTZ: f64 = 3000.0;
const HARD_KICK_DRIVE: f64 = 2.0;

/// The hard kick: a sine held and swept down hard, a tick at its start, noise and drive.
pub(super) fn hard_kick(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let f0 = HARD_KICK_LOWEST_HERTZ
        * (HARD_KICK_HIGHEST_HERTZ / HARD_KICK_LOWEST_HERTZ).powf(strike.pitch)
        * strike.tuning;
    let decay = HARD_KICK_SHORTEST_DECAY * HARD_KICK_DECAY_SPAN.powf(strike.decay);
    let hold = HARD_KICK_LONGEST_HOLD * strike.shape.powi(SQUARED);
    let sweep = HARD_KICK_MOST_DROP * strike.sweep.powf(HARD_KICK_DROP_CURVE);
    let tau = HARD_KICK_QUICKEST_DROP + HARD_KICK_DROP_TIME_SPAN * strike.sweep.powi(SQUARED);
    let mut phase = PhaseAccumulator::new(rate);
    let tick = (HARD_KICK_TICK_SECONDS * rate) as usize;
    let mut body: Vec<f64> = (0..length(decay + hold, rate))
        .map(|place| {
            let t = place as f64 / rate;
            let level = if t < hold { 1.0 } else { (-T60 * (t - hold) / decay).exp() };
            let mut sample = phase.next(f0 * (1.0 + sweep * (-t / tau).exp())).sin() * level;
            if place < tick {
                sample += strike.color * (HALF + HALF * strike.hardness);
            }
            sample
        })
        .collect();
    let noise_level = HARD_KICK_NOISE_LEVEL + HARD_KICK_NOISE_COLOR * strike.color;
    let burst = NoiseBurst {
        level: noise_level,
        decay: HARD_KICK_NOISE_DECAY,
        center: HARD_KICK_NOISE_HERTZ,
    };
    noise_burst(&mut body, noise, rate, burst);
    clip(&mut body, HARD_KICK_DRIVE);
    body
}
