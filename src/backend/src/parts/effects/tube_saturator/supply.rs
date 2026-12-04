// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The supply that every stage of Tube Saturator shares, which sags as the output draws current on loud passages and
//! turns the whole chain down with it: the glue.

use crate::dsp::flushed;

/// How fast the supply sags under a loud passage, and how fast it recovers.
const SAG_SECONDS: f64 = 0.005;
const RECOVERY_SECONDS: f64 = 0.1;
/// How far the supply sags for a draw of full scale, with Pentode and Triode all the way up.
const MOST_DEPTH: f64 = 4.5;

pub(super) struct SharedSupply {
    depth: f64,
    sag_share: f64,
    recovery_share: f64,
    draw: f64,
}

impl SharedSupply {
    /// A supply that sags by the mean of how hard the two tubes are pushed, each from 0 to 1.
    pub(super) fn new(pushed: f64, rate: f64) -> SharedSupply {
        SharedSupply {
            depth: MOST_DEPTH * pushed,
            sag_share: 1.0 - (-1.0 / (SAG_SECONDS * rate)).exp(),
            recovery_share: 1.0 - (-1.0 / (RECOVERY_SECONDS * rate)).exp(),
            draw: 0.0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.draw = 0.0;
    }

    /// What the chain's gain is now, from 1 at rest down, the supply's sag following the output's draw.
    #[inline]
    pub(super) fn gain(&self) -> f64 {
        1.0 / (1.0 + self.depth * self.draw)
    }

    /// The output's draw for one sample, which the supply follows.
    #[inline]
    pub(super) fn draw(&mut self, output: f64) {
        let wanted = output.abs();
        let share = if wanted > self.draw {
            self.sag_share
        } else {
            self.recovery_share
        };
        self.draw = flushed(self.draw + (wanted - self.draw) * share);
    }
}
