// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A signal that only jumps from level to level, each jump a band-limited step at its own moment between samples.
//!
//! After SameBoy's band-limited synthesizer (Core/apu.c, `band_limited_init` and `band_limited_update`), Lior Halphon,
//! MIT: a sinc under an exact Blackman window, cut off at 15/16 of half the rate, summed over each sample's 256 places,
//! every place's sum made exactly one. The implementation is our own.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// The samples a step takes, and the places within a sample it can fall on.
const WIDTH: usize = 64;
const PLACES: usize = 256;
const MIDDLE: usize = WIDTH / 2;
const CUTOFF: f64 = 15.0 / 16.0;
/// The exact Blackman window's three weights.
const WINDOW: [f64; 3] = [7938.0 / 18608.0, 9240.0 / 18608.0, 1430.0 / 18608.0];

/// How much of a step of one each of its samples adds, for each place within a sample it falls on.
pub struct StepKernel {
    places: Vec<[f32; WIDTH]>,
}

impl StepKernel {
    /// The one kernel every step is drawn with, built the first time an instrument that needs it is compiled.
    pub(crate) fn shared() -> &'static StepKernel {
        static KERNEL: OnceLock<StepKernel> = OnceLock::new();
        KERNEL.get_or_init(StepKernel::new)
    }

    fn new() -> StepKernel {
        let length = WIDTH * PLACES;
        let impulse: Vec<f64> = (0..length).map(|at| windowed_sinc(at, length)).collect();
        let total: f64 = impulse.iter().sum();
        let places = (0..PLACES).map(|place| step_samples(&impulse, place, total)).collect();
        StepKernel { places }
    }
}

/// The kernel at a point of its length.
fn windowed_sinc(at: usize, length: usize) -> f64 {
    let turn = TAU * at as f64 / length as f64;
    let [flat, one_turn, two_turns] = WINDOW;
    let window = flat - one_turn * turn.cos() + two_turns * (2.0 * turn).cos();
    let angle = (at as f64 - (MIDDLE * PLACES) as f64) * PI / PLACES as f64 * CUTOFF;
    let sinc = if angle == 0.0 { 1.0 } else { angle.sin() / angle };
    sinc * window
}

/// What each sample of a step at a place adds, the middle one taking what the rounding of the others leaves.
fn step_samples(impulse: &[f64], place: usize, total: f64) -> [f32; WIDTH] {
    let mut samples = std::array::from_fn(|sample| {
        let first = sample * PLACES;
        let covered = first.saturating_sub(place)..first + PLACES - place;
        (impulse[covered].iter().sum::<f64>() / total) as f32
    });
    let sum: f64 = samples.iter().copied().map(f64::from).sum();
    samples[MIDDLE] += (1.0 - sum) as f32;
    samples
}

/// One voice's jumping signal, half a kernel late: the level it has jumped to, and what its last steps still add to
/// each sample to come.
#[derive(Clone, Copy)]
pub(crate) struct SteppedLevel {
    level: f64,
    sum: f64,
    coming: [f32; 2 * WIDTH],
    at: usize,
}

impl Default for SteppedLevel {
    fn default() -> SteppedLevel {
        SteppedLevel { level: 0.0, sum: 0.0, coming: [0.0; 2 * WIDTH], at: 0 }
    }
}

impl SteppedLevel {
    /// Jump to a level, a share of a sample before the next sample.
    #[inline]
    pub(crate) fn jump_to(&mut self, kernel: &StepKernel, level: f64, before: f64) {
        if level == self.level {
            return;
        }
        let height = (level - self.level) as f32;
        self.level = level;
        let place = ((1.0 - before) * PLACES as f64) as usize;
        let samples = &kernel.places[place.min(PLACES - 1)];
        for (coming, share) in self.coming[self.at..self.at + WIDTH].iter_mut().zip(samples) {
            *coming += height * share;
        }
    }

    /// The next sample.
    #[inline]
    pub(crate) fn next(&mut self) -> f64 {
        self.sum += f64::from(self.coming[self.at]);
        self.at += 1;
        if self.at == WIDTH {
            self.coming.copy_within(WIDTH.., 0);
            self.coming[WIDTH..].fill(0.0);
            self.at = 0;
        }
        self.sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::stray_decibels;
    use crate::dsp::testing::SECOND;

    /// The most a step's level may stray from the one it jumps to once it is past.
    const NEAR: f64 = 1e-5;

    #[test]
    fn a_step_reaches_its_level_and_stays() {
        let mut signal = SteppedLevel::default();
        let (level, before) = (0.75, 0.3);
        signal.jump_to(StepKernel::shared(), level, before);
        let samples: Vec<f64> = (0..SECOND).map(|_| signal.next()).collect();
        assert!(samples[WIDTH..].iter().all(|sample| (sample - level).abs() < NEAR));
    }

    /// A square of steps at 2999 Hz has nothing that is not its harmonic within 60 dB of it.
    #[test]
    fn a_square_of_steps_stays_clean_on_a_high_note() {
        let (hertz, quiet) = (2_999, -60.0);
        let step = 2.0 * hertz as f64 / SECOND as f64;
        let (mut signal, mut half_cycles, mut level) = (SteppedLevel::default(), 0.0, 1.0);
        let samples: Vec<f32> = (0..2 * SECOND)
            .map(|_| {
                half_cycles += step;
                if half_cycles >= 1.0 {
                    half_cycles -= 1.0;
                    level = -level;
                    signal.jump_to(StepKernel::shared(), level, half_cycles / step);
                }
                signal.next() as f32
            })
            .collect();
        let stray = stray_decibels(&samples, SECOND, hertz);
        assert!(stray < quiet, "{stray:.1} dB");
    }
}
