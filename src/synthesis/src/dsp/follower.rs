// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tube joined straight to the plate before it, which gives that plate's volts to what comes after: where the plate
//! rises far enough the follower's grid conducts and loads it, which rounds the wave's upper half.

use super::averaged_table::{AveragedTable, ReachedInput, TableSpan};
use super::triode::ConductingGrid;

/// The plate's volts over rest that the table spans, past what a stage's supply lets it reach, and its points.
const LOWEST_VOLTS: f64 = -240.0;
const HIGHEST_VOLTS: f64 = 240.0;
const POINTS: usize = 512;

/// The follower as it plays.
#[derive(Clone, Debug)]
pub(crate) struct CathodeFollower {
    curve: AveragedTable,
    rest: f64,
    last: ReachedInput,
}

impl CathodeFollower {
    /// The follower whose grid conducts some volts over rest, behind the ohms of the plate before it.
    pub(crate) fn new(conducts_over: f64, plate_ohms: f64) -> CathodeFollower {
        let grid = ConductingGrid::new(conducts_over, plate_ohms);
        let span = TableSpan { lowest: LOWEST_VOLTS, highest: HIGHEST_VOLTS, points: POINTS };
        let values: Vec<f64> =
            (0..POINTS).map(|point| grid.driven(span.input(point)).volts).collect();
        let curve = AveragedTable::new(span, &values);
        CathodeFollower { rest: curve.value(0.0), last: curve.reached(0.0), curve }
    }

    /// One sample of the plate's volts over rest to the follower's.
    #[inline]
    pub(crate) fn process(&mut self, volts: f64) -> f64 {
        self.curve.average_to(&mut self.last, volts) - self.rest
    }

    /// Clears a state that is not a number.
    pub(crate) fn flush(&mut self) {
        if !self.last.is_finite() {
            self.reset();
        }
    }

    /// Goes on from the state of the follower that an edit replaces.
    pub(crate) fn carry(&mut self, from: &CathodeFollower) {
        self.last = from.last;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.last = self.curve.reached(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plate's volts pass until 60 V over rest, and from there only the share that the grid's 2 kilohms leave
    /// behind the plate's 100.
    #[test]
    fn the_upper_half_is_loaded_and_the_lower_passes() {
        let (conducts_at, plate_ohms, near) = (60.0, 100_000.0, 1.0);
        let mut follower = CathodeFollower::new(conducts_at, plate_ohms);
        let cases = [(-150.0, -150.0), (0.0, 0.0), (30.0, 30.0), (120.0, 61.2)];
        for (plate, expected) in cases {
            follower.process(plate);
            let found = follower.process(plate);
            assert!((found - expected).abs() < near, "{plate} V: {found}");
        }
    }
}
