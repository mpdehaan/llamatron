// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The current a tube's plate draws, from its grid's and its plate's voltages above its cathode.

/// How a tube is fitted to the equations. The fits are the program's own, of a tube of each kind.
pub struct Fit {
    pub amplification: f64,
    pub exponent: f64,
    pub current_divisor: f64,
    /// How gradually the current begins as the grid rises from cutoff.
    pub cutoff: f64,
    /// For a triode, how low a plate voltage still follows its law, squared; for a pentode, the plate voltage of its
    /// curve's knee.
    pub plate: f64,
}

pub enum Tube {
    Triode(Fit),
    /// A pentode, with its screen's voltage as a share of the supply.
    Pentode {
        fit: Fit,
        screen_share: f64,
    },
}

/// The equations' 1 + sgn(E1), while the tube conducts.
const CONDUCTING: f64 = 2.0;
/// Past this, the softened corner of the exponential is its straight line to the last bit of a number.
const STRAIGHT_EXPONENT: f64 = 40.0;
const LEAST_PLATE_VOLTS: f64 = 1e-3;

/// The voltages of a tube's parts above its cathode, and its supply's.
pub struct Volts {
    pub grid: f64,
    pub plate: f64,
    pub supply: f64,
}

impl Tube {
    /// The plate's current in amperes.
    // After Koren, "Improved vacuum tube models for SPICE simulations" (Glass Audio, 1996); our own implementation.
    pub fn current(&self, volts: &Volts) -> f64 {
        let plate = volts.plate.max(LEAST_PLATE_VOLTS);
        match self {
            Tube::Triode(fit) => {
                let reach =
                    1.0 / fit.amplification + volts.grid / (fit.plate + plate * plate).sqrt();
                let drive = plate / fit.cutoff * softened(fit.cutoff * reach);
                CONDUCTING * drive.powf(fit.exponent) / fit.current_divisor
            }
            Tube::Pentode { fit, screen_share } => {
                let screen = (volts.supply * screen_share).max(LEAST_PLATE_VOLTS);
                let reach = 1.0 / fit.amplification + volts.grid / screen;
                let drive = screen / fit.cutoff * softened(fit.cutoff * reach);
                let knee = (plate / fit.plate).atan();
                CONDUCTING * drive.powf(fit.exponent) / fit.current_divisor * knee
            }
        }
    }
}

/// ln(1 + e^x): nothing far below 0, and x far above it.
fn softened(exponent: f64) -> f64 {
    if exponent > STRAIGHT_EXPONENT {
        return exponent;
    }
    exponent.exp().ln_1p()
}
