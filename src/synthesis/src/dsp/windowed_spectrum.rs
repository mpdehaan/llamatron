// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The size of each frequency in a piece of sound, both its sides together, the piece read through a raised-cosine window
//! so that its ends make no frequencies of their own.

use std::f64::consts::TAU;
use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use super::HALF;

/// How many times smaller than the number of samples a full-level sine's line is: half its energy is in the line under
/// zero, and half of its height is lost to the window.
const SINE_SHARE: f64 = 4.0;
/// A sample's left and right.
const SIDES: usize = 2;

/// Reads the spectra of pieces of sound that are all of one length, the window and the transform worked out once.
pub struct SpectrumReader {
    window: Vec<f64>,
    transform: Arc<dyn Fft<f64>>,
}

impl SpectrumReader {
    /// A reader of pieces of a number of samples.
    pub fn new(samples: usize) -> SpectrumReader {
        let shape = |place: usize| HALF - HALF * (TAU * place as f64 / samples as f64).cos();
        SpectrumReader {
            window: (0..samples).map(shape).collect(),
            transform: FftPlanner::new().plan_fft_forward(samples.max(1)),
        }
    }

    /// The size of each line of a piece's spectrum, from nothing up to half the rate, 1 for a sine at full level: each
    /// sample a left and a right side, whose energies are added. One transform reads both, since what a line and the one
    /// as far under zero have together is what the two sides have together.
    pub fn line_sizes(&self, samples: impl Iterator<Item = [f64; SIDES]>) -> Vec<f64> {
        let shaped = samples.zip(&self.window);
        let mut lines: Vec<Complex<f64>> =
            shaped.map(|([left, right], gain)| Complex::new(left * gain, right * gain)).collect();
        let length = self.window.len();
        lines.resize(length, Complex::default());
        self.transform.process(&mut lines);
        let full = length as f64 / SINE_SHARE;
        let size = |line: usize| {
            let mirrored = lines[(length - line) % length].norm_sqr();
            (HALF * (lines[line].norm_sqr() + mirrored)).sqrt() / full
        };
        (0..length / 2).map(size).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENGTH: usize = 1024;
    /// Lines far enough from each other that the window mixes none with another.
    const LEFT_LINE: usize = 40;
    const RIGHT_LINE: usize = 200;
    const CLOSE: f64 = 1e-9;

    /// A sine at full level on one side is a line of size 1, whichever side it is on, and nothing is where neither side
    /// sounds.
    #[test]
    fn a_full_level_sine_on_either_side_is_a_line_of_size_one() {
        let sine = |line: usize, place: usize| (TAU * (line * place) as f64 / LENGTH as f64).sin();
        let samples = (0..LENGTH).map(|place| [sine(LEFT_LINE, place), sine(RIGHT_LINE, place)]);
        let sizes = SpectrumReader::new(LENGTH).line_sizes(samples);
        for line in [LEFT_LINE, RIGHT_LINE] {
            assert!((sizes[line] - 1.0).abs() < CLOSE, "{line}: {}", sizes[line]);
        }
        assert!(sizes[(LEFT_LINE + RIGHT_LINE) / 2] < CLOSE);
    }
}
