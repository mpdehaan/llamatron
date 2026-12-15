// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the filters of four stages in a loop share: a quick tanh, the spread between units, and the closed form of the
//! stages' moves towards their equations' solution.

use crate::dsp::{signed_draw, GOLDEN_GAMMA};

pub(crate) const STAGES: usize = 4;
/// The continued fraction's [7/6] rational for tanh: the top's coefficients, x(135135 + 17325x² + 378x⁴ + x⁶), and the
/// bottom's, 135135 + 62370x² + 3150x⁴ + 28x⁶.
const TANH_TOP: [f64; 3] = [135_135.0, 17_325.0, 378.0];
const TANH_BOTTOM: [f64; 4] = [135_135.0, 62_370.0, 3_150.0, 28.0];
/// Where the units' xorshift starts again if its state is ever empty.
const XORSHIFT_RESTART: u64 = 0x2545_F491_4F6C_DD1D;

/// Past this the rational tanh has reached one, to the precision a sample holds.
const TANH_END: f64 = 4.97;

/// The hyperbolic tangent by its continued fraction's [7/6] rational, within a few millionths of the true value and
/// held at one past TANH_END; several times cheaper than the library's, which the ladder calls dozens of times a sample.
// The continued fraction of tanh, a textbook result (Lambert); the rational's coefficients are its convergent.
#[inline]
pub(crate) fn fast_tanh(x: f64) -> f64 {
    if x.abs() >= TANH_END {
        return 1f64.copysign(x);
    }
    let square = x * x;
    let [t0, t1, t2] = TANH_TOP;
    let [b0, b1, b2, b3] = TANH_BOTTOM;
    let top = x * (t0 + square * (t1 + square * (t2 + square)));
    let bottom = b0 + square * (b1 + square * (b2 + square * b3));
    top / bottom
}

/// A seeded xorshift's next draw, from -1 to 1.
#[inline]
pub(crate) fn draw(state: &mut u64) -> f64 {
    signed_draw(state, XORSHIFT_RESTART)
}

/// How far a unit's parts may be off: each capacitor's share of its value, and each pair's least and most offset.
pub(crate) struct StageSpread {
    pub(crate) capacitors: f64,
    pub(crate) least_offset: f64,
    pub(crate) most_offset: f64,
}

/// The parts of one four-stage filter that are its own: each stage's capacitor's share of its value and each pair's offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StageUnit {
    pub(crate) capacitors: [f64; STAGES],
    pub(crate) offsets: [f64; STAGES],
    /// Each offset's own tanh, worked out once, which each stage's curve takes away so that it passes through nothing.
    pub(crate) rests: [f64; STAGES],
    /// One over each capacitor's share, worked out once, by which the stages' gains are multiplied as the cutoff moves.
    pub(crate) capacitor_inverses: [f64; STAGES],
}

impl StageUnit {
    /// A unit seeded by a number, such as the instrument's, so that the same number always makes the same unit.
    pub(crate) fn seeded(seed: u64, spread: &StageSpread) -> StageUnit {
        let mut state = seed.wrapping_mul(GOLDEN_GAMMA) | 1;
        let capacitors = std::array::from_fn(|_| 1.0 + spread.capacitors * draw(&mut state));
        let offsets = std::array::from_fn(|_| {
            let size = spread.least_offset
                + (spread.most_offset - spread.least_offset) * (draw(&mut state) + 1.0) / 2.0;
            size.copysign(draw(&mut state))
        });
        let rests = offsets.map(fast_tanh);
        StageUnit {
            capacitors,
            offsets,
            rests,
            capacitor_inverses: capacitors.map(|capacitor| 1.0 / capacitor),
        }
    }

    /// A unit of perfectly matched parts, which no circuit is: for the tests that hear what the spread adds.
    #[cfg(test)]
    #[cfg(test)]
    pub(crate) fn matched() -> StageUnit {
        StageUnit {
            capacitors: [1.0; STAGES],
            offsets: [0.0; STAGES],
            rests: [0.0; STAGES],
            capacitor_inverses: [1.0; STAGES],
        }
    }
}

/// The stages' equations at one guess of Newton's method: how far each is from what it wants, its own slope, the slope
/// by which the stage before enters it, and the slope by which the last enters the first.
pub(crate) struct StageEquations {
    pub(crate) wanted: [f64; STAGES],
    pub(crate) diagonal: [f64; STAGES],
    pub(crate) coupling: [f64; STAGES],
    pub(crate) from_last: f64,
}

impl StageEquations {
    /// How far each stage moves. Each move is written as alpha and beta times the first's, which the first's own equation
    /// then settles.
    #[inline]
    pub(crate) fn moves(&self) -> [f64; STAGES] {
        let (mut alpha, mut beta) = ([0.0; STAGES], [0.0; STAGES]);
        beta[0] = 1.0;
        // Each stage's diagonal divides both its alpha and its beta, so it is turned over once and multiplied by; the
        // four turn over side by side, ahead of the alphas' chain, which then runs on multiplications alone.
        let inverse = self.diagonal.map(|entry| 1.0 / entry);
        for stage in 1..STAGES {
            let before = stage - 1;
            alpha[stage] =
                (self.wanted[stage] + self.coupling[stage] * alpha[before]) * inverse[stage];
            beta[stage] = self.coupling[stage] * beta[before] * inverse[stage];
        }
        let last = STAGES - 1;
        let first = (self.wanted[0] - self.from_last * alpha[last])
            / (self.diagonal[0] + self.from_last * beta[last]);
        std::array::from_fn(|stage| alpha[stage] + beta[stage] * first)
    }
}
