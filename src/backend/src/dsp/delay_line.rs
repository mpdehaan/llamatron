// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A delay line read between its samples.

use crate::dsp::flushed;

pub struct DelayLine {
    samples: Vec<f64>,
    mask: usize,
    latest: usize,
}

/// How many samples a reading weighs past the one it falls on.
const READ_AHEAD: usize = 4;

impl DelayLine {
    pub fn new(longest: usize) -> DelayLine {
        let length = (longest + READ_AHEAD).next_power_of_two();
        DelayLine {
            samples: vec![0.0; length],
            mask: length - 1,
            latest: 0,
        }
    }

    pub fn reset(&mut self) {
        self.samples.fill(0.0);
    }

    #[inline]
    pub fn push(&mut self, sample: f64) {
        self.latest = (self.latest + 1) & self.mask;
        self.samples[self.latest] = flushed(sample);
    }

    /// The sample pushed a whole number of samples ago.
    #[inline]
    pub fn at(&self, delay: usize) -> f64 {
        self.samples[(self.latest + self.samples.len() - delay) & self.mask]
    }

    /// What was pushed a number of samples ago, at least one, by a cubic through the four samples around it.
    #[inline]
    pub fn read(&self, delay: f64) -> f64 {
        let delay = delay.max(1.0);
        let whole = delay as usize;
        let share = delay - whole as f64;
        let newer = self.at(whole - 1);
        let near = self.at(whole);
        let far = self.at(whole + 1);
        let older = self.at(whole + 1 + 1);
        let slope = (far - newer) / 2.0;
        let bend = newer - near * NEAR_BEND + far * 2.0 - older / 2.0;
        let turn = (older - newer) / 2.0 + (near - far) * NEAR_TURN;
        near + share * (slope + share * (bend + share * turn))
    }
}

/// The cubic Hermite's weights.
const NEAR_BEND: f64 = 2.5;
const NEAR_TURN: f64 = 1.5;
