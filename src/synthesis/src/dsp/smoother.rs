// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value that glides toward where it is set, a sample at a time, so that a setting moved while a sound plays moves
//! the sound without a click or a zipper.

/// How near its target a gliding value counts as there, where it stops gliding.
const ARRIVED: f64 = 1e-9;
/// How long a setting moved while a sound plays takes to glide to its new place, in seconds.
pub(crate) const GLIDE_SECONDS: f64 = 0.01;

/// A value gliding toward its target along a one-pole curve.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Smoother {
    value: f64,
    target: f64,
    /// What the distance left is multiplied by each sample.
    keeps: f64,
}

impl Smoother {
    /// A value standing at a place, which glides to a new target in about a time, in seconds, at a sample rate.
    pub(crate) fn at(value: f64, seconds: f64, rate: f64) -> Smoother {
        Smoother { value, target: value, keeps: (-1.0 / (seconds * rate)).exp() }
    }

    /// Where it now stands.
    #[inline]
    pub(crate) fn value(&self) -> f64 {
        self.value
    }

    /// Where it glides to.
    pub(crate) fn target(&self) -> f64 {
        self.target
    }

    /// Glide to a new place.
    pub(crate) fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Whether it is still on its way.
    #[inline]
    pub(crate) fn is_moving(&self) -> bool {
        self.value != self.target
    }

    /// One sample's glide.
    #[inline]
    pub(crate) fn advance(&mut self) {
        let left = self.target - self.value;
        if left.abs() < ARRIVED {
            self.value = self.target;
            return;
        }
        self.value = self.target - left * self.keeps;
    }

    /// One sample's glide, and where it then stands.
    #[inline]
    pub(crate) fn next_value(&mut self) -> f64 {
        self.advance();
        self.value
    }

    /// Stand where another one stands, keeping its own target, so that it glides on from there.
    pub(crate) fn carry(&mut self, from: &Smoother) {
        self.value = from.value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// A smoother glides to its target, nearly two thirds of the way in its time and all the way after a few times,
    /// never past it, and it stands still once there.
    #[test]
    fn a_smoother_glides_to_its_target_and_stops() {
        let seconds = 0.01;
        let target = 1.0;
        let mut smoother = Smoother::at(0.0, seconds, RATE);
        smoother.set_target(target);
        let time = (seconds * RATE) as usize;
        let mut last = 0.0;
        for _ in 0..time {
            smoother.advance();
            assert!(smoother.value() >= last && smoother.value() <= target);
            last = smoother.value();
        }
        let one_time_constant = 1.0 - (-1.0f64).exp();
        let near = 0.01;
        assert!((smoother.value() - one_time_constant).abs() < near, "{}", smoother.value());
        let settled = 30;
        for _ in 0..time * settled {
            smoother.advance();
        }
        assert_eq!(smoother.value(), target);
        assert!(!smoother.is_moving());
    }
}
