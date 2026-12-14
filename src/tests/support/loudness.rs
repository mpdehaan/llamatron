// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud a stereo sound is as the ear weighs it: its K-weighted, gated integrated loudness, as Recommendation ITU-R
//! BS.1770-4 defines it, in LUFS.
//!
//! The K weighting is two second-order sections: a high shelf of about +4 dB above 1.7 kHz, for the head, and a
//! high-pass at 38 Hz. The standard gives their coefficients at 48 kHz alone; here they are worked out at any rate from
//! the analog shelf and high-pass those coefficients come from, as Brecht De Man derives them ("Evaluation of
//! Implementations of the EBU R128 Loudness Measurement", AES Convention 145, 2018), which reproduces the standard's
//! 48 kHz coefficients. Blocks of 400 ms, a new one every 100 ms, are gated twice: at -70 LUFS, then at 10 LU under the
//! loudness of the blocks the first gate passed.

use std::f64::consts::PI;

use llamatron_synthesis::dsp::Biquad;

/// The shelf's corner in hertz, its gain in decibels, its Q and the share of its gain its band takes.
const SHELF_HERTZ: f64 = 1681.974450955533;
const SHELF_DECIBELS: f64 = 3.999843853973347;
const SHELF_Q: f64 = 0.7071752369554196;
const SHELF_BAND_POWER: f64 = 0.4996667741545416;
/// The high-pass's corner in hertz and its Q.
const HIGH_PASS_HERTZ: f64 = 38.13547087602444;
const HIGH_PASS_Q: f64 = 0.5003270373238773;
/// The offset the standard adds to a block's power in decibels, and the decibels of a power decade.
const LOUDNESS_OFFSET: f64 = -0.691;
const DECIBELS_A_POWER_DECADE: f64 = 10.0;
const DECIBELS_AN_AMPLITUDE_DECADE: f64 = 20.0;
const DECIBEL_BASE: f64 = 10.0;
/// A block's length and the step between blocks, in seconds; the absolute gate in LUFS and the relative gate in LU.
const BLOCK_SECONDS: f64 = 0.4;
const STEP_SECONDS: f64 = 0.1;
const ABSOLUTE_GATE: f64 = -70.0;
const RELATIVE_GATE: f64 = -10.0;
/// The loudness given to silence, under any gate.
const SILENCE: f64 = f64::NEG_INFINITY;
const STEREO: usize = 2;
/// The factor two the sections' middle coefficients carry.
const TWICE: f64 = 2.0;

/// The head's high shelf at a rate.
fn shelf(rate: f64) -> Biquad {
    let k = (PI * SHELF_HERTZ / rate).tan();
    let high = DECIBEL_BASE.powf(SHELF_DECIBELS / DECIBELS_AN_AMPLITUDE_DECADE);
    let band = high.powf(SHELF_BAND_POWER);
    let squared = k * k;
    Biquad::new(
        [
            high + band * k / SHELF_Q + squared,
            TWICE * (squared - high),
            high - band * k / SHELF_Q + squared,
        ],
        [1.0 + k / SHELF_Q + squared, TWICE * (squared - 1.0), 1.0 - k / SHELF_Q + squared],
    )
}

/// The high-pass at a rate, its feedforward the standard's own, unnormalized.
fn high_pass(rate: f64) -> Biquad {
    let k = (PI * HIGH_PASS_HERTZ / rate).tan();
    let (squared, norm) = (k * k, 1.0 + k / HIGH_PASS_Q + k * k);
    let feedback = [TWICE * (squared - 1.0) / norm, (1.0 - k / HIGH_PASS_Q + squared) / norm];
    Biquad::new([1.0, -TWICE, 1.0], [1.0, feedback[0], feedback[1]])
}

/// A channel through the K weighting, from rest.
fn weighted(channel: impl Iterator<Item = f64>, rate: f64) -> Vec<f64> {
    let (mut shelf, mut high_pass) = (shelf(rate), high_pass(rate));
    channel.map(|sample| high_pass.process(shelf.process(sample))).collect()
}

/// The loudness of blocks' summed mean squares, in LUFS.
fn lufs(power: f64) -> f64 {
    if power <= 0.0 {
        return SILENCE;
    }
    LOUDNESS_OFFSET + DECIBELS_A_POWER_DECADE * power.log10()
}

/// The mean of some blocks' powers.
fn mean(powers: &[f64]) -> f64 {
    powers.iter().sum::<f64>() / powers.len().max(1) as f64
}

/// The integrated loudness of a stereo sound, its samples left and right in turn, at a rate, in LUFS; silence, or a
/// sound shorter than a block, is negative infinity.
pub fn integrated_loudness(samples: &[f64], rate: f64) -> f64 {
    let weighted: Vec<Vec<f64>> = (0..STEREO)
        .map(|side| weighted(samples.iter().skip(side).step_by(STEREO).copied(), rate))
        .collect();
    let frames = weighted[0].len();
    let (block, step) = ((BLOCK_SECONDS * rate) as usize, (STEP_SECONDS * rate) as usize);
    let blocks: Vec<f64> = (0..)
        .map(|place| place * step)
        .take_while(|start| start + block <= frames)
        .map(|start| {
            let square = |channel: &Vec<f64>| {
                channel[start..start + block].iter().map(|sample| sample * sample).sum::<f64>()
            };
            weighted.iter().map(square).sum::<f64>() / block as f64
        })
        .collect();
    let audible: Vec<f64> =
        blocks.iter().copied().filter(|power| lufs(*power) > ABSOLUTE_GATE).collect();
    let relative = lufs(mean(&audible)) + RELATIVE_GATE;
    let counted: Vec<f64> =
        audible.iter().copied().filter(|power| lufs(*power) > relative).collect();
    if counted.is_empty() {
        return SILENCE;
    }
    lufs(mean(&counted))
}
