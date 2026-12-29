// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A second-order low-pass whose level follows the analog filter's nearly up to half the rate, where the bilinear
//! transform's falls too fast.
//!
//! After Martin Vicanek, "Matched Second Order Digital Filters" (2016): the poles are the analog filter's, and the
//! zeros are placed so that the level is the analog filter's at 0 Hz and at the corner. Our own implementation.

use std::f64::consts::TAU;

use crate::dsp::{Biquad, HALF, HIGHEST_SHARE, SQUARED, TWICE};

/// The cosine of a pole's angle, which becomes a hyperbolic one where the filter does not ring.
fn pole_cosine(damping: f64, angle: f64) -> f64 {
    let left = 1.0 - damping * damping;
    if left >= 0.0 {
        (left.sqrt() * angle).cos()
    } else {
        ((-left).sqrt() * angle).cosh()
    }
}

/// The low-pass at a corner and a Q.
pub(crate) fn matched_low_pass(hertz: f64, quality: f64, rate: f64) -> Biquad {
    let angle = TAU * hertz.min(HIGHEST_SHARE * rate) / rate;
    let damping = (TWICE * quality).recip();
    let radius = (-damping * angle).exp();
    let first = -TWICE * radius * pole_cosine(damping, angle);
    let second = radius * radius;
    // The squared levels at 0 Hz and at half the rate, and how the corner lies between them.
    let high = (angle * HALF).sin().powi(SQUARED);
    let low = 1.0 - high;
    let at_zero = (1.0 + first + second).powi(SQUARED);
    let at_half = (1.0 - first + second).powi(SQUARED);
    let between = -(TWICE * TWICE) * second;
    let corner = (at_zero * low + at_half * high + between * TWICE * TWICE * low * high)
        * quality.powi(SQUARED);
    let numerator_at_half = ((corner - at_zero * low) / high).max(0.0);
    let (sum, difference) = (at_zero.sqrt(), numerator_at_half.sqrt());
    let forward = HALF * (sum + difference);
    Biquad::new([forward, sum - forward, 0.0], [1.0, first, second])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::response::decibels_of;
    use crate::dsp::testing::decibels;

    /// The level follows the analog filter's formula within a decibel up to 15 kHz, at both the rates that the program
    /// usually plays at, and at the Qs of a fourth-order Butterworth filter.
    #[test]
    fn the_level_follows_the_analog_filters() {
        let corner = 4_600.0;
        let filters = [(44_100.0, 0.541), (44_100.0, 1.307), (48_000.0, 1.307)];
        let tones = [100.0, 2_000.0, 4_600.0, 7_000.0, 10_000.0, 15_000.0];
        for (rate, quality) in filters {
            let filter = matched_low_pass(corner, quality, rate);
            for hertz in tones {
                let share: f64 = hertz / corner;
                let below = (1.0 - share * share).powi(SQUARED) + (share / quality).powi(SQUARED);
                let wanted = decibels(below.sqrt().recip());
                let found = decibels_of(filter.response(hertz, rate));
                assert!((found - wanted).abs() < 1.0, "{hertz} Hz: {found:.2}, not {wanted:.2}");
            }
        }
    }
}
