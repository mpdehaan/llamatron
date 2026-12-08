// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two curves a filter's coefficients are worked out by as its cutoff moves: a cutoff moved by octaves, and the
//! bilinear transform's prewarped tangent of the cutoff's share of the rate. Where the Mod Matrix moves a cutoff at
//! audio rate both are worked out every sample, so the tangent is a rational a few times cheaper than the library's,
//! within a hundred-millionth of it, a cutoff off by under a ten-thousandth of a cent.

#[cfg(test)]
use std::cell::Cell;
use std::f64::consts::PI;

#[cfg(test)]
use crate::dsp::OCTAVE;

/// Lambert's continued fraction of the tangent, its [5/4] convergent: the top's coefficients, y(945 − 105y² + y⁴), and
/// the bottom's, 945 − 420y² + 15y⁴.
const TAN_TOP: [f64; 3] = [945.0, -105.0, 1.0];
const TAN_BOTTOM: [f64; 3] = [945.0, -420.0, 15.0];
/// The share of the rate at a quarter turn of the tangent's angle, past which the tangent is worked out from its
/// reflection, and the half a share's angle is reflected about.
const REFLECTED_FROM: f64 = 0.25;
const REFLECTED_ABOUT: f64 = 0.5;

#[cfg(test)]
thread_local! {
    /// Whether this thread's curves are the library's tangent and general power, for the tests that measure how far
    /// the quick curves move a filter's sound.
    static EXACT: Cell<bool> = const { Cell::new(false) };
}

/// A cutoff's ratio after it is moved by a number of octaves: two to their power, by the library's exp2, which is as
/// quick as a polynomial and exact where a general power is slower.
#[inline]
pub fn octaves_ratio(octaves: f64) -> f64 {
    #[cfg(test)]
    if EXACT.with(Cell::get) {
        return OCTAVE.powf(octaves);
    }
    octaves.exp2()
}

/// The bilinear transform's prewarped gain for a cutoff's share of the rate, from 0 to under a half: tan(π share). The
/// rational is within a hundred-millionth of the tangent below a quarter turn of its angle, and the tangent above it is
/// one over the tangent of the angle left to a half turn, the same rational turned over, so that it holds as closely
/// up to the highest cutoff.
// Lambert's continued fraction of the tangent, a textbook result; its [5/4] convergent.
#[inline]
pub fn prewarped(share: f64) -> f64 {
    #[cfg(test)]
    if EXACT.with(Cell::get) {
        return (PI * share).tan();
    }
    let reflected = share > REFLECTED_FROM;
    let angle = if reflected {
        PI * (REFLECTED_ABOUT - share)
    } else {
        PI * share
    };
    let square = angle * angle;
    let [t0, t1, t2] = TAN_TOP;
    let [b0, b1, b2] = TAN_BOTTOM;
    let top = angle * (t0 + square * (t1 + square * t2));
    let bottom = b0 + square * (b1 + square * b2);
    if reflected {
        bottom / top
    } else {
        top / bottom
    }
}

/// Some work done with this thread's curves the library's tangent and general power, so that a test can hear how far
/// the quick curves move a sound.
#[cfg(test)]
pub(crate) fn exactly<T>(work: impl FnOnce() -> T) -> T {
    EXACT.with(|exact| exact.set(true));
    let done = work();
    EXACT.with(|exact| exact.set(false));
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::HIGHEST_SHARE;

    /// The shares of the rate the tangent is tried at, from almost nothing to the highest cutoff.
    const TRIED_SHARES: usize = 100_000;

    #[test]
    fn the_prewarped_tangent_holds_to_a_hundred_millionth_up_to_the_highest_cutoff() {
        let closest = 2e-8;
        let largest = (1..=TRIED_SHARES)
            .map(|place| HIGHEST_SHARE * place as f64 / TRIED_SHARES as f64)
            .map(|share| {
                let exact = (PI * share).tan();
                ((prewarped(share) - exact) / exact).abs()
            })
            .fold(0.0, f64::max);
        assert!(largest < closest, "{largest:e}");
    }

    /// Where the tangent turns to its reflection it steps by no more than twice the rational's own error.
    #[test]
    fn the_prewarped_tangent_meets_its_reflection_without_a_step() {
        let (near, closest) = (1e-12, 3e-8);
        let below = prewarped(REFLECTED_FROM - near);
        let above = prewarped(REFLECTED_FROM + near);
        assert!((above - below).abs() < closest, "{below} against {above}");
    }

    #[test]
    fn a_cutoff_moved_by_octaves_is_two_to_their_power() {
        let (lowest, highest, steps, closest) = (-16.0, 16.0, 1000, 1e-15);
        let largest = (0..=steps)
            .map(|step| lowest + (highest - lowest) * step as f64 / steps as f64)
            .map(|moved| {
                let exact = OCTAVE.powf(moved);
                ((octaves_ratio(moved) - exact) / exact).abs()
            })
            .fold(0.0, f64::max);
        assert!(largest < closest, "{largest:e}");
    }
}
