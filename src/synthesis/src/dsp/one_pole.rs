// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One-pole filters every part may use: a high-pass and an all-pass, as Open303 makes them (Robin Schmidt, Copyright (c)
//! 2009, www.rs-met.com, MIT license).

use std::f64::consts::{PI, TAU};

use crate::dsp::flushed;
use crate::dsp::response::{sample_delay, Response, UNCHANGED};

/// After Open303 by Robin Schmidt (Copyright (c) 2009, www.rs-met.com), MIT license: its `OnePoleFilter` in HIGHPASS mode.
/// A one-pole high-pass, as Open303 makes one: its coefficients and what it keeps.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct OnePoleHighpass {
    gain: f64,
    pole: f64,
    last_in: f64,
    last_out: f64,
}

impl OnePoleHighpass {
    pub(crate) fn new(cutoff: f64, rate: f64) -> OnePoleHighpass {
        let pole = (-TAU * cutoff / rate).exp();
        OnePoleHighpass { gain: 0.5 * (1.0 + pole), pole, last_in: 0.0, last_out: 0.0 }
    }

    /// What the high-pass does to a steady sine of a frequency, at the rate that it was made for.
    pub(crate) fn response(&self, hertz: f64, rate: f64) -> Response {
        let delay = sample_delay(hertz, rate);
        (UNCHANGED - delay) * self.gain / (UNCHANGED - delay * self.pole)
    }

    pub(crate) fn reset(&mut self) {
        self.last_in = 0.0;
        self.last_out = 0.0;
    }

    /// Stand as if a steady level had long been passing, none of it passed on, as a coupling capacitor long charged.
    pub(crate) fn charge(&mut self, level: f64) {
        self.last_in = level;
        self.last_out = 0.0;
    }

    /// Go on from the state of the one an edit replaces, keeping its own corner.
    pub(crate) fn carry(&mut self, from: &OnePoleHighpass) {
        self.last_in = from.last_in;
        self.last_out = from.last_out;
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let out = self.gain * (input - self.last_in) + self.pole * self.last_out;
        self.last_in = input;
        self.last_out = flushed(out);
        self.last_out
    }
}

/// After Open303 by Robin Schmidt (Copyright (c) 2009, www.rs-met.com), MIT license: its `OnePoleFilter` in ALLPASS mode.
/// A one-pole all-pass, which moves the phase of the low end and leaves its level.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct OnePoleAllpass {
    coefficient: f64,
    last_in: f64,
    last_out: f64,
}

impl OnePoleAllpass {
    pub(crate) fn new(cutoff: f64, rate: f64) -> OnePoleAllpass {
        let t = (PI * cutoff / rate).tan();
        OnePoleAllpass { coefficient: (t - 1.0) / (t + 1.0), last_in: 0.0, last_out: 0.0 }
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let out = self.coefficient * input + self.last_in - self.coefficient * self.last_out;
        self.last_in = input;
        self.last_out = flushed(out);
        self.last_out
    }
}
