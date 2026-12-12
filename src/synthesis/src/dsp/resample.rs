// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs a process at a sample rate of its own inside the engine's: each sample goes down to the process's rate and back
//! up, both by windowed sincs.

use std::f64::consts::{PI, TAU};

/// How many samples each reading weighs, and how many places between two samples are tabled.
const TAPS: usize = 48;
const HALF_TAPS: f64 = 24.0;
const PLACES: usize = 256;
const RING: usize = 64;
const RING_MASK: usize = RING - 1;
const BLACKMAN_FLAT: f64 = 0.42;
const BLACKMAN_FIRST: f64 = 0.5;
const BLACKMAN_SECOND: f64 = 0.08;
/// The process's band against half its own rate.
const BAND: f64 = 0.97;

/// The last samples of one side.
#[derive(Clone)]
struct Ring {
    samples: [f64; RING],
    latest: usize,
}

impl Ring {
    fn new() -> Ring {
        Ring { samples: [0.0; RING], latest: 0 }
    }

    #[inline]
    fn push(&mut self, sample: f64) {
        self.latest = (self.latest + 1) & RING_MASK;
        self.samples[self.latest] = sample;
    }

    /// What it held a share of a sample after half its taps ago.
    #[inline]
    fn read(&self, kernel: &Kernel, share: f64) -> f64 {
        let row = kernel.row(share);
        let mut sum = 0.0;
        for (tap, weight) in row.iter().enumerate() {
            sum += self.samples[(self.latest + RING - tap) & RING_MASK] * weight;
        }
        sum
    }
}

/// A windowed sinc, tabled at each place between two samples.
struct Kernel {
    rows: Vec<[f64; TAPS]>,
}

impl Kernel {
    /// `cutoff` is the band kept, against half the rate of the samples it weighs.
    fn new(cutoff: f64) -> Kernel {
        let rows =
            (0..=PLACES).map(|place| kernel_row(cutoff, place as f64 / PLACES as f64)).collect();
        Kernel { rows }
    }

    #[inline]
    fn row(&self, share: f64) -> &[f64; TAPS] {
        let place = (share * PLACES as f64).round() as usize;
        &self.rows[place.min(PLACES)]
    }
}

fn kernel_row(cutoff: f64, share: f64) -> [f64; TAPS] {
    let mut row: [f64; TAPS] = std::array::from_fn(|tap| {
        let from_middle = tap as f64 - HALF_TAPS + share;
        let turn = (from_middle + HALF_TAPS) / TAPS as f64;
        let window = BLACKMAN_FLAT - BLACKMAN_FIRST * (TAU * turn).cos()
            + BLACKMAN_SECOND * (2.0 * TAU * turn).cos();
        sinc(from_middle * cutoff) * cutoff * window.max(0.0)
    });
    let sum: f64 = row.iter().sum();
    for weight in row.iter_mut() {
        *weight /= sum;
    }
    row
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    (PI * x).sin() / (PI * x)
}

/// A pair of sides.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct StereoPair {
    pub(crate) left: f64,
    pub(crate) right: f64,
}

pub(crate) struct Resampler {
    down: Kernel,
    up: Kernel,
    /// How many of the process's samples pass for each of the engine's.
    ratio: f64,
    clock: f64,
    input_left: Ring,
    input_right: Ring,
    output_left: Ring,
    output_right: Ring,
}

impl Resampler {
    pub(crate) fn new(inner_rate: f64, rate: f64) -> Resampler {
        let ratio = (inner_rate / rate).min(1.0);
        Resampler {
            down: Kernel::new(ratio * BAND),
            up: Kernel::new(BAND),
            ratio,
            clock: 0.0,
            input_left: Ring::new(),
            input_right: Ring::new(),
            output_left: Ring::new(),
            output_right: Ring::new(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.clock = 0.0;
        self.input_left = Ring::new();
        self.input_right = Ring::new();
        self.output_left = Ring::new();
        self.output_right = Ring::new();
    }

    /// One of the engine's samples through a process that runs at its own rate.
    #[inline]
    pub(crate) fn process(
        &mut self,
        input: StereoPair,
        mut inner: impl FnMut(StereoPair) -> StereoPair,
    ) -> StereoPair {
        self.input_left.push(input.left);
        self.input_right.push(input.right);
        self.clock += self.ratio;
        if self.clock >= 1.0 {
            self.clock -= 1.0;
            let late = (self.clock / self.ratio).min(1.0);
            let taken = StereoPair {
                left: self.input_left.read(&self.down, 1.0 - late),
                right: self.input_right.read(&self.down, 1.0 - late),
            };
            let made = inner(taken);
            self.output_left.push(made.left);
            self.output_right.push(made.right);
        }
        StereoPair {
            left: self.output_left.read(&self.up, self.clock.min(1.0)),
            right: self.output_right.read(&self.up, self.clock.min(1.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, sine, RATE, SECOND, TENTH_SECOND};

    const INNER_RATE: f64 = 20_000.0;

    fn level_through(hertz: f64) -> f64 {
        let mut resampler = Resampler::new(INNER_RATE, RATE);
        let mut squares = 0.0;
        for place in 0..SECOND {
            let sample = sine(hertz, 1.0, place);
            let sides = StereoPair { left: sample, right: sample };
            let out = resampler.process(sides, |sides| sides);
            if place >= TENTH_SECOND {
                squares += out.left * out.left;
            }
        }
        let mean = squares / (SECOND - TENTH_SECOND) as f64;
        decibels((2.0 * mean).sqrt())
    }

    #[test]
    fn it_passes_its_band_and_stops_what_is_above_it() {
        let (low, high, above) = (440.0, 7000.0, 13_000.0);
        let (flat, stopped) = (0.5, -50.0);
        assert!(level_through(low).abs() < flat);
        assert!(level_through(high).abs() < flat, "{}", level_through(high));
        assert!(level_through(above) < stopped, "{}", level_through(above));
    }
}
