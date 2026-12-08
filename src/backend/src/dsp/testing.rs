// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend's tests share: the sample rate they play at, a second's and half a second's samples at it, the
//! tones they play through a part, and how far apart two renders of one sound are.

use std::f64::consts::TAU;

use super::resample::Sides;

/// The sample rate the tests play at, in hertz, and a second, half, a quarter, an eighth and a tenth of one of its
/// samples.
pub(crate) const RATE: f64 = 48000.0;
pub(crate) const SECOND: usize = 48000;
pub(crate) const HALF_SECOND: usize = 24000;
pub(crate) const QUARTER_SECOND: usize = 12000;
pub(crate) const EIGHTH_SECOND: usize = 6000;
pub(crate) const TENTH_SECOND: usize = 4800;
/// Two seconds of samples, long enough for a filter to settle and a tone's harmonics to be read.
pub(crate) const TWO_SECONDS: usize = 96000;

/// The decibels a render's difference is written in when two renders are the same to the last bit.
pub(crate) const NO_DIFFERENCE: f64 = f64::NEG_INFINITY;

/// A sine at a frequency and a level, at a sample of the tests' rate.
pub(crate) fn sine(hertz: f64, level: f64, place: usize) -> f64 {
    level * (TAU * hertz * place as f64 / RATE).sin()
}

pub(crate) fn rms(samples: &[f32]) -> f64 {
    let squares = samples.iter().map(|sample| *sample as f64 * *sample as f64);
    (squares.sum::<f64>() / samples.len() as f64).sqrt()
}

pub(crate) fn decibels(amplitude: f64) -> f64 {
    super::DECIBELS_A_DECADE * amplitude.log10()
}

/// Short plucked notes, as a synth often plays them: a 220 Hz tone at half scale dying away over 150 ms, struck twice
/// a second, at a sample of the tests' rate.
pub(crate) fn plucked(place: usize) -> f64 {
    let (hertz, level, fall_seconds) = (220.0, 0.5, 0.15);
    let age = (place % HALF_SECOND) as f64 / RATE;
    sine(hertz, level, place) * (-age / fall_seconds).exp()
}

/// The level in decibels of what a stereo effect plays on its left against three seconds of plucked notes played into
/// both its sides, counting the tails the notes leave.
pub(crate) fn plucked_level(mut process: impl FnMut(Sides) -> Sides) -> f64 {
    let seconds = 3;
    let (mut dry, mut wet) = (0.0, 0.0);
    for place in 0..seconds * SECOND {
        let note = plucked(place);
        let heard = process(Sides {
            left: note,
            right: note,
        });
        dry += note * note;
        wet += heard.left * heard.left;
    }
    super::DECIBELS_A_POWER_DECADE * (wet / dry).log10()
}

/// A naive saw at a frequency and a level, at a sample of the tests' rate, rich in harmonics for a filter to work on.
pub(crate) fn saw(hertz: f64, level: f64, place: usize) -> f64 {
    let phase = (hertz * place as f64 / RATE).fract();
    level * (super::OCTAVE * phase - 1.0)
}

/// How far one render strays from another of the same sound: the largest difference between their samples, in
/// decibels under the reference's own root mean square level.
pub(crate) fn difference_decibels(reference: &[f64], other: &[f64]) -> f64 {
    let power = reference.iter().map(|sample| sample * sample).sum::<f64>();
    let level = (power / reference.len() as f64).sqrt();
    let largest = reference
        .iter()
        .zip(other)
        .map(|(first, second)| (first - second).abs())
        .fold(0.0, f64::max);
    if largest == 0.0 {
        return NO_DIFFERENCE;
    }
    decibels(largest / level)
}
