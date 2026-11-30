// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The snare: detuned tones and snapped noise.

use std::f64::consts::PI;

use super::{clip, length, Phase, Strike, T60, TWICE};
use crate::dsp::{self, Biquad, Random, BUTTERWORTH_Q};

/// A triangle wave at a phase, from the arcsine of its sine, scaled to full.
fn triangle(angle: f64) -> f64 {
    TWICE / PI * angle.sin().asin()
}

/// The snare's voicing: its lower tone's lowest pitch in hertz and the factor Pitch spans; its upper tone's ratio to it,
/// spread a little by Color; its shortest decay and Decay's span; its rattle's high pass, from its lowest by Color's
/// span; Sweep's bump's time; the tones' share of the decay; the snap's length and its boost; the tones' and the
/// rattle's levels, the rattle's part by velocity; and its drive.
const SNARE_LOWEST_HERTZ: f64 = 120.0;
const SNARE_PITCH_SPAN: f64 = 4.0;
const SNARE_UPPER_RATIO: f64 = 1.47;
const SNARE_UPPER_SPREAD: f64 = 0.04;
const SNARE_SHORTEST_DECAY: f64 = 0.06;
const SNARE_DECAY_SPAN: f64 = 15.0;
const SNARE_RATTLE_LOWEST_HERTZ: f64 = 600.0;
const SNARE_RATTLE_COLOR_HERTZ: f64 = 3400.0;
const SNARE_BUMP_SECONDS: f64 = 0.008;
const SNARE_TONES_DECAY: f64 = 0.35;
const SNARE_SNAP_SECONDS: f64 = 0.003;
const SNARE_SNAP_BOOST: f64 = 2.0;
const SNARE_TONES_LEVEL: f64 = 0.6;
const SNARE_RATTLE_LEVEL: f64 = 0.6;
const SNARE_RATTLE_VELOCITY: f64 = 0.4;
const SNARE_DRIVE: f64 = 3.0;

/// The snare: two detuned triangle tones and snapped, high-passed noise, Shape trading one for the other.
pub(super) fn snare(strike: &Strike, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let f1 = SNARE_LOWEST_HERTZ * SNARE_PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let f2 = f1 * SNARE_UPPER_RATIO * (1.0 + SNARE_UPPER_SPREAD * strike.color);
    let decay = SNARE_SHORTEST_DECAY * SNARE_DECAY_SPAN.powf(strike.decay);
    let count = length(decay, rate);
    let mut rattle: Vec<f64> = (0..count).map(|_| noise.normal()).collect();
    let rattle_hertz = SNARE_RATTLE_LOWEST_HERTZ + SNARE_RATTLE_COLOR_HERTZ * strike.color;
    dsp::filtered(
        &mut [Biquad::high_pass(rattle_hertz, BUTTERWORTH_Q, rate)],
        &mut rattle,
    );
    let (mut first, mut second) = (Phase::new(rate), Phase::new(rate));
    let mut body: Vec<f64> = rattle
        .iter()
        .enumerate()
        .map(|(place, rattled)| {
            let t = place as f64 / rate;
            let bump = 1.0 + strike.sweep * (-t / SNARE_BUMP_SECONDS).exp();
            let tones = (triangle(first.next(f1 * bump)) + triangle(second.next(f2 * bump)))
                * (-T60 * t / (SNARE_TONES_DECAY * decay)).exp();
            let snap = if t < SNARE_SNAP_SECONDS {
                SNARE_SNAP_BOOST
            } else {
                1.0
            } * (-T60 * t / decay).exp();
            tones * (1.0 - strike.shape) * SNARE_TONES_LEVEL
                + rattled
                    * snap
                    * (SNARE_RATTLE_LEVEL + SNARE_RATTLE_VELOCITY * strike.hardness)
                    * strike.shape
        })
        .collect();
    clip(&mut body, SNARE_DRIVE);
    body
}
