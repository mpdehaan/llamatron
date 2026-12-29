// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The laws of one triode: the current of its plate, and the volts of its grid once the grid conducts.
//!
//! The plate's current is Norman Koren's equation ("Improved vacuum tube models for SPICE simulations", Glass Audio,
//! 1996), with its constants for the high-gain twin triode. The conducting grid is a resistor with a rounded corner,
//! solved in closed form with the resistance of what drives it. Our own implementation.

use crate::dsp::{HALF, SQUARED};

/// Koren's constants for the high-gain twin triode: its amplification, its exponent, and its three fitted numbers.
pub(crate) const AMPLIFICATION: f64 = 100.0;
const EXPONENT: f64 = 1.4;
const CURRENT_DIVISOR: f64 = 1_060.0;
const KNEE: f64 = 600.0;
const PLATE_CORNER: f64 = 300.0;
/// Over this exponent the logarithm of one more than its power is the exponent itself.
const LARGEST_EXPONENT: f64 = 40.0;
/// Under this the tube is shut, and nothing is divided by it.
const SMALLEST_DRIVE: f64 = 1e-30;
/// The resistance of a conducting grid in ohms, and how round its corner is in volts.
const GRID_OHMS: f64 = 2_000.0;
const GRID_CORNER: f64 = 0.1;
/// How near a current is worked out, in amperes, and the most steps that takes.
const NEAREST_CURRENT: f64 = 1e-12;
const MOST_STEPS: usize = 60;

/// The current of a plate in amperes, and how it changes with the grid's volts and with the plate's.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PlateCurrent {
    pub(crate) amperes: f64,
    pub(crate) by_grid: f64,
    pub(crate) by_plate: f64,
}

/// The current of a plate at the grid's and the plate's volts, both from the cathode.
pub(crate) fn plate_current(grid: f64, plate: f64) -> PlateCurrent {
    if plate <= 0.0 {
        return PlateCurrent::default();
    }
    let reach = (PLATE_CORNER + plate * plate).sqrt();
    let exponent = KNEE * (AMPLIFICATION.recip() + grid / reach);
    let (softened, share) = if exponent > LARGEST_EXPONENT {
        (exponent, 1.0)
    } else {
        let power = exponent.exp();
        (power.ln_1p(), power / (1.0 + power))
    };
    let drive = plate / KNEE * softened;
    if drive < SMALLEST_DRIVE {
        return PlateCurrent::default();
    }
    let amperes = 2.0 * drive.powf(EXPONENT) / CURRENT_DIVISOR;
    let by_drive = EXPONENT * amperes / drive;
    PlateCurrent {
        amperes,
        by_grid: by_drive * plate * share / reach,
        by_plate: by_drive
            * (softened / KNEE - plate * share * grid * plate / reach.powi(SQUARED + 1)),
    }
}

/// The resistors around a tube, from its supply through the plate and out of the cathode, and the supply's volts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LoadLine {
    pub(crate) supply_volts: f64,
    pub(crate) plate_ohms: f64,
    pub(crate) cathode_ohms: f64,
}

impl LoadLine {
    /// The plate's current with the grid at some volts from the end of the cathode's resistor, by Newton's method from
    /// a guess, each step limited to where the current can be.
    pub(crate) fn current(&self, grid: f64, guess: f64) -> f64 {
        let ohms = self.plate_ohms + self.cathode_ohms;
        let (mut lowest, mut highest) = (0.0, (self.supply_volts / ohms).max(0.0));
        let mut current = guess.clamp(lowest, highest);
        for _ in 0..MOST_STEPS {
            let drawn = plate_current(
                grid - current * self.cathode_ohms,
                self.supply_volts - current * ohms,
            );
            let over = drawn.amperes - current;
            if over > 0.0 {
                lowest = current;
            } else {
                highest = current;
            }
            let steep = drawn.by_grid * self.cathode_ohms + drawn.by_plate * ohms + 1.0;
            let next = current + over / steep;
            let next =
                if next < lowest || next > highest { HALF * (lowest + highest) } else { next };
            if (next - current).abs() < NEAREST_CURRENT {
                return next;
            }
            current = next;
        }
        current
    }
}

/// A grid that begins to conduct at some volts, behind the resistance of what drives it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ConductingGrid {
    /// Where the grid begins to conduct, in volts.
    pub(crate) from_volts: f64,
    straight: f64,
    bent: f64,
    corner: f64,
}

/// What a grid does to the volts that drive it: its own volts, how they change with the driving ones, and its current in
/// amperes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GridVolts {
    pub(crate) volts: f64,
    pub(crate) slope: f64,
    pub(crate) amperes: f64,
}

impl ConductingGrid {
    /// A grid that conducts from some volts on, driven through a resistance in ohms.
    pub(crate) fn new(from_volts: f64, source_ohms: f64) -> ConductingGrid {
        let ratio = source_ohms / (2.0 * GRID_OHMS);
        let whole = 1.0 + 2.0 * ratio;
        ConductingGrid {
            from_volts,
            straight: (1.0 + ratio) / whole,
            bent: ratio / whole,
            corner: whole * GRID_CORNER * GRID_CORNER,
        }
    }

    /// The grid for the volts that drive it, before the resistance.
    #[inline]
    pub(crate) fn driven(&self, volts: f64) -> GridVolts {
        let over = volts - self.from_volts;
        let root = (over * over + self.corner).sqrt();
        let above = over * self.straight - self.bent * root;
        GridVolts {
            volts: above + self.from_volts,
            slope: self.straight - self.bent * over / root,
            amperes: above.max(0.0) / GRID_OHMS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tube's own data sheet (Philips Data Handbook, January 1970) gives a plate's current, its slope in amperes a
    /// volt of the grid, and a stage's current at a supply through 100 kilohms; the equation is a fit to a tube's
    /// curves, so each is met within a quarter.
    #[test]
    fn the_equation_is_near_the_tubes_data_sheet() {
        let near = 0.25;
        let (grid, plate, amperes, slope) = (-2.0, 250.0, 1.2e-3, 1.6e-3);
        let found = plate_current(grid, plate);
        assert!((found.amperes / amperes - 1.0).abs() < near, "{}", found.amperes);
        assert!((found.by_grid / slope - 1.0).abs() < near, "{}", found.by_grid);
        let stages = [(300.0, 1_200.0, 1.11e-3), (250.0, 1_500.0, 0.86e-3)];
        let plate_ohms = 100_000.0;
        for (supply_volts, cathode_ohms, amperes) in stages {
            let line = LoadLine { supply_volts, plate_ohms, cathode_ohms };
            let found = line.current(0.0, 0.0);
            assert!((found / amperes - 1.0).abs() < near, "{supply_volts} V: {found}");
        }
    }

    /// A grid follows what drives it until it conducts, and then only by the share that its own resistance leaves of the
    /// driving one's.
    #[test]
    fn a_grid_clips_softly_where_it_conducts() {
        let (conducts, source, near) = (1.5, 68_000.0, 0.06);
        let grid = ConductingGrid::new(conducts, source);
        let share = GRID_OHMS / (GRID_OHMS + source);
        let (under, over, over_volts, near_share) = (-10.0, 11.5, 10.0, 0.05);
        for (driving, expected) in
            [(under, under), (0.0, 0.0), (over, conducts + over_volts * share)]
        {
            let found = grid.driven(driving);
            assert!((found.volts - expected).abs() < near, "{driving} V: {}", found.volts);
        }
        assert_eq!(grid.driven(0.0).amperes, 0.0);
        let (current, expected) = (grid.driven(over).amperes, over_volts / (GRID_OHMS + source));
        assert!((current / expected - 1.0).abs() < near_share, "{current} A, not {expected}");
    }
}
