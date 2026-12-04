// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tube's current solved against its load, read from a table by the grid's voltage and the supply's.

use super::current::{Tube, Volts};

/// A tube and the resistors around it.
pub struct Circuit {
    pub tube: Tube,
    pub load_ohms: f64,
    /// The part of the cathode's resistor that no capacitor bypasses, which makes the stage cleaner.
    pub feedback_ohms: f64,
    /// The grid's voltages that the table reaches from and to.
    pub lowest_grid: f64,
    pub highest_grid: f64,
}

const GRID_STEPS: usize = 384;
const SUPPLY_STEPS: usize = 12;
const HIGHEST_SUPPLY: f64 = 420.0;
/// Halvings of the current's range, each a bit of its precision.
const SOLVING_STEPS: usize = 36;
/// The points a cubic needs on either side of its span.
const POINTS_BEFORE: usize = 1;
const POINTS_AFTER: usize = 2;

pub struct Curve {
    /// A supply after another, each the currents of every grid voltage.
    currents: Vec<f32>,
    lowest_grid: f64,
    steps_a_volt: f64,
}

impl Curve {
    pub fn solved(circuit: &Circuit) -> Curve {
        let span = circuit.highest_grid - circuit.lowest_grid;
        let mut currents = Vec::with_capacity(GRID_STEPS * SUPPLY_STEPS);
        for row in 0..SUPPLY_STEPS {
            let supply = HIGHEST_SUPPLY * row as f64 / (SUPPLY_STEPS - 1) as f64;
            for column in 0..GRID_STEPS {
                let grid = circuit.lowest_grid + span * column as f64 / (GRID_STEPS - 1) as f64;
                currents.push(circuit.current(grid, supply) as f32);
            }
        }
        Curve {
            currents,
            lowest_grid: circuit.lowest_grid,
            steps_a_volt: (GRID_STEPS - 1) as f64 / span,
        }
    }

    /// The current in amperes, a cubic along the grid and a line along the supply, which hardly moves.
    #[inline]
    pub fn current(&self, grid: f64, supply: f64) -> f64 {
        let row = (supply / HIGHEST_SUPPLY).clamp(0.0, 1.0) * (SUPPLY_STEPS - 1) as f64;
        let lower = (row as usize).min(SUPPLY_STEPS - POINTS_AFTER);
        let share = row - lower as f64;
        let first = POINTS_BEFORE as f64;
        let last = (GRID_STEPS - POINTS_AFTER) as f64 - 1.0;
        let column = ((grid - self.lowest_grid) * self.steps_a_volt).clamp(first, last);
        let below = self.along(lower, column);
        let above = self.along(lower + 1, column);
        (below + (above - below) * share).max(0.0)
    }

    /// Catmull and Rom's cubic through a row's four nearest points.
    #[inline]
    fn along(&self, row: usize, column: f64) -> f64 {
        let whole = column as usize;
        let place = column - whole as f64;
        let from = row * GRID_STEPS + whole - POINTS_BEFORE;
        let [before, start, end, after] = [
            self.currents[from],
            self.currents[from + POINTS_BEFORE],
            self.currents[from + POINTS_BEFORE + 1],
            self.currents[from + POINTS_BEFORE + POINTS_AFTER],
        ]
        .map(f64::from);
        let slope_in = 0.5 * (end - before);
        let slope_out = 0.5 * (after - start);
        let rise = end - start;
        let square = slope_in + slope_out - 2.0 * rise;
        let bend = rise - slope_in - square;
        start + place * (slope_in + place * (bend + place * square))
    }
}

impl Circuit {
    /// The one current at which what the tube draws is what its load lets through.
    fn current(&self, grid: f64, supply: f64) -> f64 {
        let ohms = self.load_ohms + self.feedback_ohms;
        let (mut low, mut high) = (0.0, supply / ohms);
        for _ in 0..SOLVING_STEPS {
            let tried = 0.5 * (low + high);
            let drawn = self.tube.current(&Volts {
                grid: grid - self.feedback_ohms * tried,
                plate: supply - ohms * tried,
                supply,
            });
            if drawn > tried {
                low = tried;
            } else {
                high = tried;
            }
        }
        0.5 * (low + high)
    }
}
