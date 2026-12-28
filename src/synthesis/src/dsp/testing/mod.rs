// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend's tests share: the sample rate they play at, a second's and half a second's samples at it, the
//! tones they play through a part, how far apart two renders of one sound are, the limits a speaker's sake sets, the
//! readings of one played note, and how loud a sound is as the ear weighs it.

pub mod loudness;
pub mod note_readings;
pub mod speaker_limits;

use std::f64::consts::TAU;

use llamatron_math::constants::units::PAIR;

#[cfg(test)]
use super::resample::StereoPair;

/// The sample rate the tests play at, in hertz, and a second, half, a quarter, an eighth and a tenth of one of its
/// samples.
pub const RATE: f64 = 48000.0;
pub const SECOND: usize = 48000;
pub const HALF_SECOND: usize = 24000;
pub const QUARTER_SECOND: usize = 12000;
pub const EIGHTH_SECOND: usize = 6000;
pub const TENTH_SECOND: usize = 4800;
/// Two seconds of samples, long enough for a filter to settle and a tone's harmonics to be read.
pub const TWO_SECONDS: usize = 96000;

/// The decibels a render's difference is written in when two renders are the same to the last bit.
pub const NO_DIFFERENCE: f64 = f64::NEG_INFINITY;

/// The smallest energy a ratio is taken of, so that silence divides by nothing.
pub(crate) const SMALLEST_ENERGY: f64 = 1e-30;

/// The four terms of the Blackman-Harris window, each the weight of the cosine of its own multiple of the angle: its
/// side lobes lie 92 dB under its peak.
pub(crate) const BLACKMAN_HARRIS: [f64; 4] = [0.35875, -0.48829, 0.14128, -0.01168];

/// A sine at a frequency and a level, at a sample of the tests' rate.
pub fn sine(hertz: f64, level: f64, place: usize) -> f64 {
    level * (TAU * hertz * place as f64 / RATE).sin()
}

pub fn rms(samples: &[f32]) -> f64 {
    let squares = samples.iter().map(|sample| *sample as f64 * *sample as f64);
    (squares.sum::<f64>() / samples.len() as f64).sqrt()
}

/// The loudest sample of a sound, as a share of full scale.
pub fn loudest_of(samples: &[f64]) -> f64 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

/// The samples of a corner, three in a row.
const CORNER: usize = 3;

/// The sharpest corner of a sound: the largest change of its slope from one sample to the next, which a click makes far
/// larger than any wave without a jump.
pub fn sharpest_corner<Sample: Copy + Into<f64>>(samples: &[Sample]) -> f64 {
    let corner = |three: &[Sample]| {
        let [before, at, after] = [three[0], three[1], three[CORNER - 1]].map(Into::into);
        (before - 2.0 * at + after).abs()
    };
    samples.windows(CORNER).map(corner).fold(0.0, f64::max)
}

/// A click: a jump from one sample to the next larger, by a thousandth of full scale (-60 dB), than any jump the same
/// sound makes with nothing that could click.
pub const CLICK_ABOVE: f32 = 1e-3;

/// The largest jump of a playing from one sample to the next.
pub fn largest_jump(playing: &[f32]) -> f32 {
    playing.windows(PAIR).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max)
}

pub fn decibels(amplitude: f64) -> f64 {
    super::DECIBELS_A_DECADE * amplitude.log10()
}

/// Short plucked notes, as a synth often plays them: a 220 Hz tone at half scale dying away over 150 ms, struck twice
/// a second, at a sample of the tests' rate.
pub fn plucked(place: usize) -> f64 {
    let (hertz, level, fall_seconds) = (220.0, 0.5, 0.15);
    let age = (place % HALF_SECOND) as f64 / RATE;
    sine(hertz, level, place) * (-age / fall_seconds).exp()
}

/// The level in decibels of what a stereo effect plays on its left against three seconds of plucked notes played into
/// both its sides, counting the tails the notes leave.
#[cfg(test)]
pub(crate) fn plucked_level(mut process: impl FnMut(StereoPair) -> StereoPair) -> f64 {
    let seconds = 3;
    let (mut dry, mut wet) = (0.0, 0.0);
    for place in 0..seconds * SECOND {
        let note = plucked(place);
        let heard = process(StereoPair { left: note, right: note });
        dry += note * note;
        wet += heard.left * heard.left;
    }
    super::DECIBELS_A_POWER_DECADE * (wet / dry).log10()
}

/// How many decibels a processor raises or lowers a steady sine at a frequency and a level, once it has settled: the
/// second half of a second of it against the sine's own.
#[cfg(test)]
pub(crate) fn level_change(hertz: f64, level: f64, mut process: impl FnMut(f64) -> f64) -> f64 {
    let (mut before, mut after) = (0.0, 0.0);
    for place in 0..SECOND {
        let input = sine(hertz, level, place);
        let out = process(input);
        if place >= HALF_SECOND {
            before += input * input;
            after += out * out;
        }
    }
    super::DECIBELS_A_POWER_DECADE * (after / before).log10()
}

/// The decibels a decay is measured by, and the level under which a frame is silence, left out of a measure.
#[cfg(test)]
const DECAY_DECIBELS: f64 = 60.0;
#[cfg(test)]
const SILENT_DECIBELS: f64 = -150.0;

/// The values up to some places before and after one of them.
#[cfg(test)]
pub(crate) fn around<Value>(values: &[Value], place: usize, reach: usize) -> &[Value] {
    &values[place.saturating_sub(reach)..(place + reach + 1).min(values.len())]
}

/// From the lowest of some values to the highest, and a margin further each way.
#[cfg(test)]
pub(crate) fn span_of(
    values: impl IntoIterator<Item = f64>,
    margin: f64,
) -> std::ops::RangeInclusive<f64> {
    let whole = (f64::INFINITY, f64::NEG_INFINITY);
    let (lowest, highest) = values
        .into_iter()
        .fold(whole, |(lowest, highest), value| (lowest.min(value), highest.max(value)));
    lowest - margin..=highest + margin
}

/// The decay that a stretch of levels in decibels falls at, each a frame of some samples, in seconds to fall 60 dB, by
/// the straight line through them, the frames from the first of silence on left out.
#[cfg(test)]
pub(crate) fn measured_decay(levels: &[f64], frame: usize) -> f64 {
    let levels: Vec<f64> =
        levels.iter().copied().take_while(|level| *level > SILENT_DECIBELS).collect();
    let count = levels.len() as f64;
    let times: Vec<f64> = (0..levels.len()).map(|place| (place * frame) as f64 / RATE).collect();
    let mean_time = times.iter().sum::<f64>() / count;
    let mean_level = levels.iter().sum::<f64>() / count;
    let rise: f64 = times
        .iter()
        .zip(&levels)
        .map(|(time, level)| (time - mean_time) * (level - mean_level))
        .sum();
    let run: f64 = times.iter().map(|time| (time - mean_time) * (time - mean_time)).sum();
    -DECAY_DECIBELS / (rise / run)
}

/// The two parts of a sound turned down to nothing hertz, and how many times each is smoothed.
#[cfg(test)]
const TURNED_PARTS: usize = 2;
#[cfg(test)]
const SMOOTHINGS: usize = 2;

/// The level in decibels of each frame of some samples in a band about a third of an octave wide round a frequency:
/// the sound turned down to nothing hertz from the frequency and smoothed twice.
#[cfg(test)]
pub(crate) fn band_levels(samples: &[f64], hertz: f64, frame: usize) -> Vec<f64> {
    let third_of_an_octave = 0.23;
    let share = 1.0 - (-TAU * hertz * third_of_an_octave / 2.0 / RATE).exp();
    let mut smoothed = [[0.0; TURNED_PARTS]; SMOOTHINGS];
    let powers: Vec<f64> = samples
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let (turned, across) = (TAU * hertz * place as f64 / RATE).sin_cos();
            let mut entering = [sample * turned, sample * across];
            for stage in &mut smoothed {
                for (state, input) in stage.iter_mut().zip(&mut entering) {
                    *state += (*input - *state) * share;
                    *input = *state;
                }
            }
            entering.iter().map(|part| part * part).sum()
        })
        .collect();
    let level = |frame: &[f64]| {
        let power = frame.iter().sum::<f64>() / frame.len() as f64;
        super::DECIBELS_A_POWER_DECADE * power.log10()
    };
    powers.chunks(frame).map(level).collect()
}

/// A naive saw at a frequency and a level, at a sample of the tests' rate, rich in harmonics for a filter to work on.
pub fn saw(hertz: f64, level: f64, place: usize) -> f64 {
    let phase = (hertz * place as f64 / RATE).fract();
    level * (super::OCTAVE * phase - 1.0)
}

/// How far one render strays from another of the same sound: the largest difference between their samples, in
/// decibels under the reference's own root mean square level.
pub fn difference_decibels(reference: &[f64], other: &[f64]) -> f64 {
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
