// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A transformer's core (.claude/notes/synthesis/EFFECTS_RESEARCH.md, 17.3), which saturates by the flux, the sound's
//! integral, and so in the bass first.

use std::f64::consts::TAU;

use crate::dsp::flushed;

/// Where the core's inductance rolls off the bass of a quiet sound.
const CORNER_HERTZ: f64 = 6.0;
/// The flux at which the core begins to saturate, at no Iron and at all of it, for a full scale of 1.
const MOST_FLUX: f64 = 2e-2;
const LEAST_FLUX: f64 = 7e-4;
/// How far past saturation the flux may be reckoned.
const MOST_SATURATION: f64 = 12.0;

pub(super) struct Iron {
    flux_top: f64,
    corner: f64,
    half_step: f64,
    flux: f64,
    last: f64,
}

impl Iron {
    pub(super) fn new(amount: f64, rate: f64) -> Iron {
        Iron {
            flux_top: MOST_FLUX * (LEAST_FLUX / MOST_FLUX).powf(amount),
            corner: TAU * CORNER_HERTZ,
            half_step: 0.5 / rate,
            flux: 0.0,
            last: 0.0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.flux = 0.0;
        self.last = 0.0;
    }

    /// The trapezoidal rule, with one pass of Newton's method from the last flux, which a sample hardly moves.
    #[inline]
    pub(super) fn process(&mut self, volts: f64) -> f64 {
        let saturation = (self.flux / self.flux_top).clamp(-MOST_SATURATION, MOST_SATURATION);
        let (grown, shrunk) = (saturation.exp(), (-saturation).exp());
        let drawn = self.corner * self.flux_top * 0.5 * (grown - shrunk);
        let slope = self.corner * 0.5 * (grown + shrunk);
        let out = self.half_step * (volts - drawn + self.last);
        let moved = out / (1.0 + self.half_step * slope);
        self.flux = flushed(self.flux + moved);
        self.last = flushed(volts - drawn - slope * moved);
        self.last
    }
}
