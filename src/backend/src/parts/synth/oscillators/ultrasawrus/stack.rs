// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A stack of detuned saws, worked out eight at a time, each with its own place from left to right.

use std::f64::consts::{FRAC_PI_4, LN_2};

use crate::dsp::Random;

const CENTS_AN_OCTAVE: f64 = 1200.0;
/// How many saws are worked out together, and how many one set detunes evenly.
pub(super) const LANES: usize = 8;
/// Left and right, which a set's saws alternate between.
const SIDES: usize = 2;
/// How much faster the detuning grows toward the outside of a set.
const DETUNE_CURVE: f64 = 1.5;
/// How far each set of eight strays from the others, in cents.
const STRAY_CENTS: f64 = 2.5;
const STRAY_SEED: u64 = 64;
/// How many samples a jump's smoothing reaches either side of it, and the cubic B-spline's coefficients.
const KERNEL_REACH: f32 = 2.0;
const INNER_WEIGHT: f32 = 4.0;
const FOUR_FACTORIAL: f32 = 24.0;

/// The seven offsets that Szabo measured, as a share of the note's frequency, and what they are scaled by at Spread 5.
// Adam Szabo, "How to Emulate the Super Saw" (KTH, 2010).
const CLASSIC_OFFSETS: [f64; 7] = [
    -0.110_023_13,
    -0.062_884_39,
    -0.019_523_56,
    0.0,
    0.019_912_21,
    0.062_165_38,
    0.107_452_42,
];
const CLASSIC_SCALE: f64 = 0.11;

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

/// The detuning of the classic seven saws, in cents.
pub(super) fn classic_cents() -> Vec<f64> {
    CLASSIC_OFFSETS
        .iter()
        .map(|offset| CENTS_AN_OCTAVE * (1.0 + offset * CLASSIC_SCALE).log2())
        .collect()
}

/// One set of saws from flat to sharp, the outermost `most` cents away.
pub(super) fn even_cents(count: usize, most: f64) -> Vec<f64> {
    let last = (count - 1) as f64;
    (0..count)
        .map(|index| curved_cents(index as f64 * 2.0 / last - 1.0, most))
        .collect()
}

/// Sets of eight, each straying a little from the others.
pub(super) fn strayed_cents(count: usize, most: f64) -> Vec<f64> {
    let mut random = Random::new(STRAY_SEED);
    let mut cents = Vec::with_capacity(count);
    for _ in 0..count / LANES {
        for each in even_cents(LANES, most) {
            cents.push(each + random.normal() * STRAY_CENTS);
        }
    }
    cents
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
        let mut lanes = Lanes {
            cents: [0.0; LANES],
            left: [0.0; LANES],
            right: [0.0; LANES],
        };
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

/// Where a saw of a set sits from left (-1) to right (1), neighbors in tune on opposite sides.
// Surge XT, OscillatorDriftUnisonCharacter.h, GPL-3.0-or-later.
fn pan_place(index: usize, set: usize) -> f64 {
    let last = (set - 1) as f64;
    let outward = (index as f64 * 2.0 / last - 1.0).abs();
    let is_past_middle = index >= set.div_ceil(SIDES);
    let side = if set % SIDES == 1 && is_past_middle {
        -outward
    } else {
        outward
    };
    if index % SIDES == 1 {
        -side
    } else {
        side
    }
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
        let samples: Vec<f32> = (0..TWO_SECONDS)
            .map(|_| state.sample(&stack[0], step, most_step).0)
            .collect();
        let stray = stray_decibels(&samples, SECOND, hertz);
        let limit = -35.0;
        assert!(stray < limit, "{stray:.1} dB");
    }
}
