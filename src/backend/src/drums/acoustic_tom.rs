// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acoustic tom: a struck circular membrane's modes.

use super::{length, Phase, Strike, HIGHEST_SHARE, SQUARED, T60, TWICE};
use crate::dsp::{self, band_pass_pair, Random};

/// A struck circular membrane: its modes at the Bessel ratios, each rung by where it is struck (Shape, from the center to
/// the edge) and how hard the mallet is (Color and the velocity, a hard mallet's short contact ringing the high modes), each
/// fading faster the higher it is, the tension gliding down after a hard hit as a real head's does, and the shell's noise.
/// The acoustic tom's voicing: its pitch from its lowest to its highest in hertz; its shortest decay and Decay's span; the
/// mallet's softest contact and how much Color and velocity shorten it; how loud a mode with a diameter of rest rings
/// at the center; how much faster each higher mode fades; the tension's glide and its time; the shell's band as a
/// multiple of the pitch, its width, its decay and its level.
const TOM_LOWEST_HERTZ: f64 = 60.0;
const TOM_HIGHEST_HERTZ: f64 = 400.0;
const TOM_SHORTEST_DECAY: f64 = 0.1;
const TOM_DECAY_SPAN: f64 = 25.0;
const TOM_SOFTEST_CONTACT: f64 = 0.004;
const TOM_CONTACT_SHORTENING: f64 = 0.0037;
const TOM_VELOCITY_HARDNESS: f64 = 0.2;
const TOM_OFF_CENTER_LEVEL: f64 = 0.15;
const TOM_HIGHER_FADE: f64 = 0.6;
const TOM_GLIDE: f64 = 0.08;
const TOM_GLIDE_SECONDS: f64 = 0.04;
const TOM_SHELL_PITCHES: f64 = 5.0;
const TOM_SHELL_Q: f64 = 1.0;
const TOM_SHELL_DECAY: f64 = 0.2;
const TOM_SHELL_LEVEL: f64 = 0.03;
/// The circular membrane's mode frequencies as ratios of its lowest, the zeros of the Bessel functions.
const MEMBRANE_RATIOS: [f64; 10] = [
    1.000, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.600, 4.060,
];
/// The modes a strike at the center rings, those with no diameter of rest.
const CENTER_MODES: [f64; 3] = [1.000, 2.296, 3.600];

pub(super) fn acoustic_tom(strike: &Strike, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let f0 = TOM_LOWEST_HERTZ
        * (TOM_HIGHEST_HERTZ / TOM_LOWEST_HERTZ).powf(strike.pitch)
        * strike.tuning;
    let decay = TOM_SHORTEST_DECAY * TOM_DECAY_SPAN.powf(strike.decay);
    let count = length(decay, rate);
    let width = TOM_SOFTEST_CONTACT
        - TOM_CONTACT_SHORTENING
            * (strike.color + TOM_VELOCITY_HARDNESS * strike.hardness).min(1.0);
    let mut body = vec![0.0; count];
    for ratio in MEMBRANE_RATIOS {
        let frequency = f0 * ratio;
        if frequency >= rate * HIGHEST_SHARE {
            continue;
        }
        let center = if CENTER_MODES.contains(&ratio) {
            1.0
        } else {
            TOM_OFF_CENTER_LEVEL
        };
        let amplitude = (center * (1.0 - strike.shape) + strike.shape)
            / (1.0 + (frequency * width * TWICE).powi(SQUARED));
        let mode_decay = decay / (1.0 + TOM_HIGHER_FADE * (ratio - 1.0));
        let mut phase = Phase::new(rate);
        for (place, sample) in body.iter_mut().enumerate() {
            let t = place as f64 / rate;
            let glide =
                1.0 + TOM_GLIDE * strike.sweep * strike.hardness * (-t / TOM_GLIDE_SECONDS).exp();
            *sample +=
                amplitude * phase.next(frequency * glide).sin() * (-T60 * t / mode_decay).exp();
        }
    }
    let mut shell: Vec<f64> = (0..count).map(|_| noise.normal()).collect();
    let [first, second] = band_pass_pair(
        (TOM_SHELL_PITCHES * f0).min(rate * HIGHEST_SHARE),
        TOM_SHELL_Q,
        rate,
    );
    dsp::filtered(&mut [first, second], &mut shell);
    for (place, (sample, rattle)) in body.iter_mut().zip(shell).enumerate() {
        *sample +=
            rattle * (-T60 * (place as f64 / rate) / TOM_SHELL_DECAY).exp() * TOM_SHELL_LEVEL;
    }
    body
}
