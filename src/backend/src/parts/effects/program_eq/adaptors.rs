// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pieces a wave digital filter is built from: a reactive part turned into a one-sample memory by the bilinear
//! rule, and the three-port series and parallel joins between two children and their parent.
//!
//! Voltage waves throughout: a port's wave toward a part is a = v + R i and the wave back is b = v - R i, so that its
//! voltage is (a + b) / 2. Each join's port toward its parent is matched to it, so that the wave it sends up does not
//! depend on what comes down.
// After Fettweis, "Wave Digital Filters: Theory and Practice" (Proc. IEEE, 1986), and Werner's adaptor notation; our
// own implementation.

use crate::dsp::flushed;

/// A capacitor or an inductor: the wave it took in a sample ago, which it sends back, as itself or reversed.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reactance {
    last: f64,
}

impl Reactance {
    /// A capacitor's port resistance, half the sample's time over its capacitance.
    pub(super) fn capacitor_resistance(farads: f64, rate: f64) -> f64 {
        1.0 / (2.0 * farads * rate)
    }

    /// An inductor's port resistance, twice its inductance over the sample's time.
    pub(super) fn inductor_resistance(henries: f64, rate: f64) -> f64 {
        2.0 * henries * rate
    }

    /// The wave a capacitor sends back.
    #[inline]
    pub(super) fn capacitor_wave(&self) -> f64 {
        self.last
    }

    /// The wave an inductor sends back.
    #[inline]
    pub(super) fn inductor_wave(&self) -> f64 {
        -self.last
    }

    /// Take in the wave that came down to it.
    #[inline]
    pub(super) fn take(&mut self, wave: f64) {
        self.last = flushed(wave);
    }

    /// Back to rest.
    pub(super) fn reset(&mut self) {
        self.last = 0.0;
    }
}

/// The waves a join sends down to its two children.
#[derive(Clone, Copy, Debug)]
pub(super) struct Down {
    pub(super) first: f64,
    pub(super) second: f64,
}

/// A series join: its two children carry one current, and their voltages add.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Series {
    /// The first child's share of the join's resistance.
    first_share: f64,
}

impl Series {
    /// Set the join for its children's resistances, and give its own, their sum.
    pub(super) fn set(&mut self, first: f64, second: f64) -> f64 {
        let whole = first + second;
        self.first_share = first / whole;
        whole
    }

    /// The wave the join sends up, from the waves its children send it.
    #[inline]
    pub(super) fn up(first: f64, second: f64) -> f64 {
        -(first + second)
    }

    /// The waves the join sends down to its children, from the wave that came down to it and theirs.
    #[inline]
    pub(super) fn down(&self, wave: f64, first: f64, second: f64) -> Down {
        let sum = first + second + wave;
        Down {
            first: first - self.first_share * sum,
            second: second - (1.0 - self.first_share) * sum,
        }
    }
}

/// A parallel join: its two children share one voltage, and their currents add.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Parallel {
    /// The first child's share of the join's conductance.
    first_share: f64,
}

impl Parallel {
    /// Set the join for its children's resistances, and give its own, theirs in parallel.
    pub(super) fn set(&mut self, first: f64, second: f64) -> f64 {
        let whole = first + second;
        self.first_share = second / whole;
        first * second / whole
    }

    /// The wave the join sends up, from the waves its children send it.
    #[inline]
    pub(super) fn up(&self, first: f64, second: f64) -> f64 {
        self.first_share * first + (1.0 - self.first_share) * second
    }

    /// The waves the join sends down to its children, from the wave that came down to it, the wave it sent up, and
    /// theirs.
    #[inline]
    pub(super) fn down(wave: f64, sent_up: f64, first: f64, second: f64) -> Down {
        let doubled_voltage = wave + sent_up;
        Down {
            first: doubled_voltage - first,
            second: doubled_voltage - second,
        }
    }
}
