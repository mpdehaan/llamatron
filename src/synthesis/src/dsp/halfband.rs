// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A low-pass at a quarter of the rate, at one rate: the oversampler's polyphase pair of all-pass chains run on every
//! sample, `H(z) = (A0(z^2) + z^-1 A1(z^2)) / 2`, about 77 dB down from just over a quarter of the rate and flat below
//! it, for a part that reads its sound up to twice as fast and must first take away what would fold
//! (`../llamatron_designs/notes/research/shimmer.md`, 3.3). The coefficients are the oversampler's (`oversample.rs`),
//! from hiir's design (WTFPL); the implementation is our own.

use super::flushed;
use super::oversample::{CHAINS, COEFFICIENTS, COEFFICIENT_COUNT};

/// How many first-order stages each of the two chains has.
const STAGES: usize = COEFFICIENT_COUNT / CHAINS;

/// One first-order all-pass in the square of the delay: its last two inputs and outputs.
#[derive(Clone, Copy, Debug, Default)]
struct SquaredAllpass {
    inputs: [f64; CHAINS],
    outputs: [f64; CHAINS],
}

impl SquaredAllpass {
    #[inline]
    fn process(&mut self, input: f64, coefficient: f64) -> f64 {
        let [newer_input, older_input] = self.inputs;
        let [newer_output, older_output] = self.outputs;
        let output = flushed(coefficient * (input - older_output) + older_input);
        self.inputs = [input, newer_input];
        self.outputs = [output, newer_output];
        output
    }
}

/// The low-pass's two chains, and the second chain's last output, which the sum takes a sample late.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct HalfbandLowPass {
    even: [SquaredAllpass; STAGES],
    odd: [SquaredAllpass; STAGES],
    odd_before: f64,
}

impl HalfbandLowPass {
    pub(crate) fn reset(&mut self) {
        *self = HalfbandLowPass::default();
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let (mut even, mut odd) = (input, input);
        for stage in 0..STAGES {
            even = self.even[stage].process(even, COEFFICIENTS[stage * CHAINS]);
            odd = self.odd[stage].process(odd, COEFFICIENTS[stage * CHAINS + 1]);
        }
        let output = 0.5 * (even + self.odd_before);
        self.odd_before = odd;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    /// A sine's level through the low-pass, in decibels against the sine, once it has settled.
    fn passed(hertz: f64) -> f64 {
        let mut filter = HalfbandLowPass::default();
        let out: Vec<f32> =
            (0..SECOND).map(|place| filter.process(sine(hertz, 1.0, place)) as f32).collect();
        let dry: Vec<f32> = (0..SECOND).map(|place| sine(hertz, 1.0, place) as f32).collect();
        decibels(rms(&out[TENTH_SECOND..]) / rms(&dry[TENTH_SECOND..]))
    }

    /// Below a fifth of the rate a tone passes within a tenth of a decibel; from just over a quarter of it, it is at
    /// least 70 dB down.
    #[test]
    fn it_passes_the_lower_band_and_stops_what_reading_twice_as_fast_would_fold() {
        let passing_shares = [0.002, 0.02, 0.1, 0.2];
        let stopped_shares = [0.27, 0.35, 0.45];
        let (near, down) = (0.1, -70.0);
        for hertz in passing_shares.map(|share| share * RATE) {
            assert!(passed(hertz).abs() < near, "{hertz} Hz: {:.2} dB", passed(hertz));
        }
        for hertz in stopped_shares.map(|share| share * RATE) {
            assert!(passed(hertz) < down, "{hertz} Hz: {:.1} dB", passed(hertz));
        }
    }
}
