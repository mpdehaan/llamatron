// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the ear weighs each frequency of a sound: the K weighting of Recommendation ITU-R BS.1770-4.
//!
//! The weighting is two second-order sections: a high shelf of about +4 dB above 1.7 kHz, for the head, and a
//! high-pass at 38 Hz. The standard gives their coefficients at 48 kHz alone; here they are worked out at any rate from
//! the analog shelf and high-pass those coefficients come from, as Brecht De Man derives them ("Evaluation of
//! Implementations of the EBU R128 Loudness Measurement", AES Convention 145, 2018), which reproduces the standard's
//! 48 kHz coefficients.

use std::f64::consts::PI;

use llamatron_math::constants::units::PAIR;

use crate::dsp::{decibel_gain, Biquad, TWICE};

/// The shelf's corner in hertz, its gain in decibels, its Q and the share of its gain its band takes.
const SHELF_HERTZ: f64 = 1681.974450955533;
const SHELF_DECIBELS: f64 = 3.999843853973347;
const SHELF_Q: f64 = 0.7071752369554196;
const SHELF_BAND_POWER: f64 = 0.4996667741545416;
/// The high-pass's corner in hertz and its Q.
const HIGH_PASS_HERTZ: f64 = 38.13547087602444;
const HIGH_PASS_Q: f64 = 0.5003270373238773;

/// The weighting's two sections at a rate, one after the other.
pub(crate) fn ear_weighting(rate: f64) -> [Biquad; PAIR] {
    [shelf(rate), high_pass(rate)]
}

/// How much power the ear gets from a steady sine of a frequency, as a share of the sine's own, through the weighting's
/// sections at a rate.
pub(crate) fn ear_power(weighting: &[Biquad; PAIR], hertz: f64, rate: f64) -> f64 {
    weighting.iter().map(|section| section.response(hertz, rate).norm_sqr()).product()
}

/// The head's high shelf at a rate.
fn shelf(rate: f64) -> Biquad {
    let k = (PI * SHELF_HERTZ / rate).tan();
    let high = decibel_gain(SHELF_DECIBELS);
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
