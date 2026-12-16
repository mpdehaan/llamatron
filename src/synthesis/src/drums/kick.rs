// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sine kick: a resonator swept down, its harmonics, click and noise by Color, driven at the top.

use super::{
    click, clip, length, noise_burst, DrumHitInputs, NoiseBurst, PhaseAccumulator, SECOND_HARMONIC,
    T60, THIRD_HARMONIC,
};
use crate::dsp::knob_sweep::KnobSweep;
use crate::dsp::{Random, HALF, OCTAVE, SQUARED};

/// The sine kick's voicing: its lowest pitch in hertz and the octaves Pitch spans; its shortest decay and the factor
/// Decay spans; how far its pitch drops at full Sweep, as a multiple, along a curve, over a time from its quickest to its
/// span; where Color starts adding harmonics and over what span, each harmonic's share by its divisor; the click up to a
/// third of Color; the noise from a third of Color over a third, at its level, decay and center; and the most drive.
pub(super) const KICK_LOWEST_HERTZ: f64 = 30.0;
pub(super) const KICK_OCTAVES: f64 = 3.0;
const KICK_DECAY: KnobSweep = KnobSweep::from_span(0.06, 50.0);
const KICK_MOST_DROP: f64 = 15.0;
const KICK_DROP_CURVE: f64 = 1.5;
const KICK_QUICKEST_DROP: f64 = 0.004;
const KICK_DROP_TIME_SPAN: f64 = 0.056;
const KICK_HARMONICS_FROM: f64 = 0.66;
const KICK_HARMONICS_SPAN: f64 = 0.34;
const KICK_SECOND_DIVISOR: f64 = 2.0;
const KICK_THIRD_DIVISOR: f64 = 4.0;
const KICK_CLICK_COLOR: f64 = 0.33;
const KICK_NOISE_FROM: f64 = 0.33;
const KICK_NOISE_SPAN: f64 = 0.33;
const KICK_NOISE_LEVEL: f64 = 0.3;
const KICK_NOISE_DECAY: f64 = 0.004;
const KICK_NOISE_HERTZ: f64 = 3000.0;
const KICK_MOST_DRIVE: f64 = 19.0;

/// The sine kick: a sine swept down from above its pitch, its harmonics, click and noise brought in by Color.
pub(super) fn kick(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let f0 = KICK_LOWEST_HERTZ * OCTAVE.powf(KICK_OCTAVES * strike.pitch) * strike.tuning;
    let decay = KICK_DECAY.value(strike.decay);
    let drop = KICK_MOST_DROP * strike.sweep.powf(KICK_DROP_CURVE);
    let tau = KICK_QUICKEST_DROP + KICK_DROP_TIME_SPAN * strike.sweep.powi(SQUARED);
    let harmonics = ((strike.color - KICK_HARMONICS_FROM) / KICK_HARMONICS_SPAN).max(0.0);
    let mut phase = PhaseAccumulator::new(rate);
    let mut body: Vec<f64> = (0..length(decay, rate))
        .map(|place| {
            let t = place as f64 / rate;
            let angle = phase.next(f0 * (1.0 + drop * (-t / tau).exp()));
            (angle.sin()
                + harmonics / KICK_SECOND_DIVISOR * (SECOND_HARMONIC * angle).sin()
                + harmonics / KICK_THIRD_DIVISOR * (THIRD_HARMONIC * angle).sin())
                * (-T60 * t / decay).exp()
        })
        .collect();
    click(
        &mut body,
        rate,
        (strike.color / KICK_CLICK_COLOR).min(1.0) * (HALF + HALF * strike.hardness),
    );
    let noise_level =
        ((strike.color - KICK_NOISE_FROM) / KICK_NOISE_SPAN).clamp(0.0, 1.0) * KICK_NOISE_LEVEL;
    let burst =
        NoiseBurst { level: noise_level, decay: KICK_NOISE_DECAY, center: KICK_NOISE_HERTZ };
    noise_burst(&mut body, noise, rate, burst);
    // At Shape 0 the kick is left unclipped, so that with Color 0 it is the pure decaying sine of the classic sine kick.
    if strike.shape > 0.0 {
        clip(&mut body, 1.0 + KICK_MOST_DRIVE * strike.shape.powi(SQUARED));
    }
    body
}
