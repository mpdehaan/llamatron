// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Saw's envelope, which a note's start fires and a note's end does not stop.

use crate::dsp::flushed;

/// The share of the gauge where the attack starts to slow.
const SLOW_FROM: f64 = 0.6;
const SHORTEST_DECAY: f64 = 0.012;
const LONGEST_DECAY: f64 = 4.0;
const SHORTEST_ATTACK: f64 = 0.001;
const LONGEST_ATTACK: f64 = 0.8;
/// How many time constants a decay lasts, by which it is 60 dB down.
const DECAY_CONSTANTS: f64 = 6.9;
const SILENT: f64 = 0.0005;

#[derive(Clone, Copy, Default)]
pub struct HitState {
    level: f64,
    is_rising: bool,
    has_struck: bool,
}

/// An envelope at a place on its gauge.
#[derive(Clone, Copy)]
pub struct Hit {
    attack: f64,
    decay: f64,
    /// Whether it stays at its full level for as long as the note lasts.
    pub is_on: bool,
}

impl Hit {
    pub fn at(gauge: f64) -> Hit {
        let decaying = (gauge / SLOW_FROM).clamp(0.0, 1.0);
        let slowing = ((gauge - SLOW_FROM) / (1.0 - SLOW_FROM)).clamp(0.0, 1.0);
        Hit {
            attack: SHORTEST_ATTACK * (LONGEST_ATTACK / SHORTEST_ATTACK).powf(slowing),
            decay: SHORTEST_DECAY * (LONGEST_DECAY / SHORTEST_DECAY).powf(decaying),
            is_on: gauge >= 1.0,
        }
    }
}

impl HitState {
    /// Rises again from the level it has reached.
    pub fn strike(&mut self) {
        self.is_rising = true;
        self.has_struck = true;
    }

    #[inline]
    pub fn next(&mut self, hit: Hit, rate: f64) -> f64 {
        if hit.is_on {
            self.level = (self.level + 1.0 / (SHORTEST_ATTACK * rate)).min(1.0);
            return self.level;
        }
        if self.is_rising {
            self.level += 1.0 / (hit.attack * rate);
            if self.level >= 1.0 {
                self.level = 1.0;
                self.is_rising = false;
            }
            return self.level;
        }
        self.level = flushed(self.level * (1.0 - DECAY_CONSTANTS / (hit.decay * rate)));
        self.level
    }

    pub fn is_over(&self, hit: Hit) -> bool {
        self.has_struck && !hit.is_on && !self.is_rising && self.level < SILENT
    }
}
