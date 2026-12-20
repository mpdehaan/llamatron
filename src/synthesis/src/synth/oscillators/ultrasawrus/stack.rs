// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A stack of detuned saws, worked out eight at a time, each with its own place from left to right.

use std::f64::consts::{FRAC_PI_4, LN_2};

use crate::dsp::unison::pan_place;
use crate::dsp::{Random, CENTS_AN_OCTAVE};

/// How many saws are worked out together, and how many one set detunes evenly.
pub(super) const LANES: usize = 8;
/// How much faster the detuning grows toward the outside of a set.
const DETUNE_CURVE: f64 = 1.5;
/// How far each set of eight strays from the others, in cents.
const STRAY_CENTS: f64 = 2.5;
const STRAY_SEED: u64 = 64;
/// How many samples a jump's smoothing reaches either side of it, and the cubic B-spline's coefficients.
const KERNEL_REACH: f32 = 2.0;
const INNER_WEIGHT: f32 = 4.0;
const FOUR_FACTORIAL: f32 = 24.0;

/// How far from left to right a stack reaches, from 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct StereoWidth(pub(super) f64);

/// Eight saws: their detuning at Spread 5, and their level on each side.
#[derive(Clone, Copy)]
pub(super) struct Lanes {
    cents: [f32; LANES],
    left: [f32; LANES],
    right: [f32; LANES],
}

/// What a voice remembers of eight saws.
#[derive(Clone, Copy, Default)]
pub(super) struct LaneState {
    pub(super) phases: [f32; LANES],
    ratios: [f32; LANES],
}

/// One set of saws from flat to sharp, the outermost `most` cents away.
pub(super) fn even_cents(count: usize, most: f64) -> Vec<f64> {
    (0..count).map(|index| even_lane_cents(index, count, most)).collect()
}

/// One saw's detuning in a set of saws from flat to sharp, the outermost `most` cents away.
fn even_lane_cents(index: usize, count: usize, most: f64) -> f64 {
    curved_cents(index as f64 * 2.0 / (count - 1) as f64 - 1.0, most)
}

/// Sets of eight, each to be strayed from the others by `stray`.
pub(super) fn repeated_cents(count: usize, most: f64) -> Vec<f64> {
    (0..count).map(|index| even_lane_cents(index % LANES, LANES, most)).collect()
}

/// Stray each set of eight a little from the others, the draws seeded by the instrument's number and the play's seed;
/// the cents are written again in place, nothing made, so that the audio thread can seed an instrument.
pub(super) fn stray(stack: &mut [Lanes], most: f64, seed: u64) {
    let mut random = Random::new(STRAY_SEED.wrapping_add(seed));
    for set in stack {
        for (lane, cents) in set.cents.iter_mut().enumerate() {
            *cents = (even_lane_cents(lane, LANES, most) + random.normal() * STRAY_CENTS) as f32;
        }
    }
}

fn curved_cents(place: f64, most: f64) -> f64 {
    let share = ((DETUNE_CURVE * place.abs()).exp() - 1.0) / (DETUNE_CURVE.exp() - 1.0);
    place.signum() * share * most
}

/// Saws at their detunings, `set` of them reaching from one side to the other, whose power together is one.
pub(super) fn lanes(cents: &[f64], set: usize, width: StereoWidth) -> Vec<Lanes> {
    let level = 1.0 / (cents.len() as f64).sqrt();
    let mut built = Vec::with_capacity(cents.len().div_ceil(LANES));
    for (group, members) in cents.chunks(LANES).enumerate() {
        let mut lanes = Lanes { cents: [0.0; LANES], left: [0.0; LANES], right: [0.0; LANES] };
        for (lane, each) in members.iter().enumerate() {
            let place = pan_place((group * LANES + lane) % set, set) * width.0;
            let angle = (place + 1.0) * FRAC_PI_4;
            lanes.cents[lane] = *each as f32;
            lanes.left[lane] = (angle.cos() * level) as f32;
            lanes.right[lane] = (angle.sin() * level) as f32;
        }
        built.push(lanes);
    }
    built
}

/// What a step smoothed by the integrated cubic B-spline lacks, some samples from it.
///
/// It is `dsp/blep.rs`'s residual, written as a difference of two powers so that it holds no branch.
#[inline]
fn step_residual(samples: f32) -> f32 {
    let outer = (KERNEL_REACH - samples).max(0.0);
    let inner = (1.0 - samples).max(0.0);
    let (outer_square, inner_square) = (outer * outer, inner * inner);
    (outer_square * outer_square - INNER_WEIGHT * inner_square * inner_square) / FOUR_FACTORIAL
}

impl LaneState {
    /// Work out each saw's share of the note's frequency, from how far Spread scales the detuning.
    pub(super) fn detune(&mut self, lanes: &Lanes, scale: f32) {
        let octaves = (LN_2 / CENTS_AN_OCTAVE) as f32 * scale;
        for lane in 0..LANES {
            self.ratios[lane] = (lanes.cents[lane] * octaves).exp();
        }
    }

    /// The eight saws' sum on the left and the right, for a note's step a sample.
    ///
    /// Every jump is smoothed over two samples either side. The loop holds no branch, so that the compiler works out
    /// several saws at once.
    #[inline]
    pub(super) fn sample(&mut self, lanes: &Lanes, step: f32, most_step: f32) -> (f32, f32) {
        let (mut left, mut right) = ([0.0; LANES], [0.0; LANES]);
        for lane in 0..LANES {
            let own_step = (self.ratios[lane] * step).min(most_step);
            let phase = self.phases[lane];
            let after = step_residual(phase / own_step);
            let before = step_residual((1.0 - phase) / own_step);
            let saw = 2.0 * (phase + after - before) - 1.0;
            left[lane] = saw * lanes.left[lane];
            right[lane] = saw * lanes.right[lane];
            let next = phase + own_step;
            self.phases[lane] = next - next.floor();
        }
        (left.iter().sum(), right.iter().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::stray_decibels;
    use crate::dsp::testing::{RATE, SECOND, TWO_SECONDS};

    #[test]
    fn a_high_saw_is_clean() {
        let in_tune = [0.0, 0.0];
        let mono = StereoWidth(0.0);
        let hertz = 1760;
        let most_step = 0.45;
        let stack = lanes(&in_tune, in_tune.len(), mono);
        let mut state = LaneState::default();
        let unscaled = 1.0;
        state.detune(&stack[0], unscaled);
        let step = hertz as f32 / RATE as f32;
        let samples: Vec<f32> =
            (0..TWO_SECONDS).map(|_| state.sample(&stack[0], step, most_step).0).collect();
        let stray = stray_decibels(&samples, SECOND, hertz);
        let limit = -35.0;
        assert!(stray < limit, "{stray:.1} dB");
    }

    /// Two instruments' sets of eight stray each their own way, each seeded by its instrument's number.
    #[test]
    fn each_instruments_sets_stray_their_own_way() {
        let (first, second, saws, most) = (1, 2, 16, 24.0);
        let strayed = |number: u64| {
            let mut stack = lanes(&repeated_cents(saws, most), LANES, StereoWidth(0.0));
            stray(&mut stack, most, number);
            stack.iter().flat_map(|set| set.cents).collect::<Vec<f32>>()
        };
        assert_eq!(strayed(first), strayed(first));
        assert_ne!(strayed(first), strayed(second));
    }
}
