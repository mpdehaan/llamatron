// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's gentle slope: a shelf after Peter Baxandall's published tone control of 1952, 6 dB an octave under or
//! over its turnover, lifting or cutting by its own number of decibels.

use std::f64::consts::TAU;

use crate::dsp::response::{sample_delay, Response};
use crate::dsp::{flushed, DECIBELS_A_DECADE, DECIBEL_BASE, HIGHEST_SHARE};

/// The circuit's level and the matched filter's: the quadratic's four, and the smallest outer coefficient divided by,
/// under which the shelf is flat.
const QUADRATIC_FOUR: f64 = 4.0;
const FLAT_SHELF: f64 = 1e-12;

/// Which end a shelf lifts or cuts: what lies under its turnover, or over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Under,
    Over,
}

/// A shelf's level and where it turns over.
#[derive(Clone, Copy, Debug)]
pub(super) struct ShelfLevel {
    pub(super) decibels: f64,
    pub(super) hertz: f64,
}

/// The circuit's squared gain at some hertz: one end lifted or cut by a gain, turning over at a cutoff, as a gentle
/// shelf of 6 dB an octave.
pub(super) fn circuit_power(hertz: f64, gain: f64, cutoff: f64, end: End) -> f64 {
    let ratio = hertz / cutoff;
    // The shelf is 1 + (gain - 1) times the share past the turnover: s/(s + c) over it, c/(s + c) under it.
    let (real, imaginary) = match end {
        End::Over => (ratio * ratio, ratio),
        End::Under => (1.0, -ratio),
    };
    let size = 1.0 + ratio * ratio;
    let (past_real, past_imaginary) = (real / size, imaginary / size);
    let response_real = 1.0 + (gain - 1.0) * past_real;
    let response_imaginary = (gain - 1.0) * past_imaginary;
    response_real * response_real + response_imaginary * response_imaginary
}

/// A gentle shelf: a first-order filter's two feed-forward coefficients and its feedback, with its last input and
/// output.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct GentleShelf {
    forward: f64,
    forward_last: f64,
    back: f64,
    last_in: f64,
    last_out: f64,
}

impl GentleShelf {
    /// Set the shelf to lift or cut one end by some decibels, turning over at some hertz, keeping what it holds. A cut
    /// moves the turnover by the cut's own gain, so that it is the exact mirror of a lift of as many decibels, as deep
    /// and turning at the same place, rather than a shallower cut.
    // The filter's level is matched to the circuit's at the bottom of the band, at the turnover and at the top, rather
    // than warped by the bilinear transform, which would squeeze the circuit's whole treble into the band and lift too
    // much near its top: after Vicanek, "Matched One-Pole Digital Shelving Filters" (2016). The design's working is our
    // own: a first-order filter's squared level is (B0 + B1 cos w)/(A0 + A1 cos w), and the three levels make a
    // quadratic for its feedback whose roots multiply to one, the stable one taken.
    pub(super) fn set(&mut self, level: ShelfLevel, end: End, rate: f64) {
        let gain = DECIBEL_BASE.powf(level.decibels / DECIBELS_A_DECADE);
        let cutoff = match (gain < 1.0, end) {
            (false, _) => level.hertz,
            (true, End::Under) => level.hertz / gain,
            (true, End::Over) => level.hertz * gain,
        };
        let matched = cutoff.min(HIGHEST_SHARE * rate);
        let bottom = circuit_power(0.0, gain, cutoff, end);
        let top = circuit_power(rate / 2.0, gain, cutoff, end);
        let middle = circuit_power(matched, gain, cutoff, end);
        let cosine = (TAU * matched / rate).cos();
        let (low_share, high_share) = ((1.0 + cosine) / 2.0, (1.0 - cosine) / 2.0);
        let outer = bottom * low_share + top * high_share - middle;
        let inner = 2.0 * (bottom * low_share - top * high_share - middle * cosine);
        let back = if outer.abs() < FLAT_SHELF {
            0.0
        } else {
            let root = (inner * inner - QUADRATIC_FOUR * outer * outer).max(0.0).sqrt();
            let first = (-inner + root) / (2.0 * outer);
            if first.abs() <= 1.0 {
                first
            } else {
                1.0 / first
            }
        };
        let at_bottom = bottom.sqrt() * (1.0 + back);
        let at_top = top.sqrt() * (1.0 - back);
        self.forward = (at_bottom + at_top) / 2.0;
        self.forward_last = (at_bottom - at_top) / 2.0;
        self.back = back;
    }

    /// What the shelf does to a steady sine of a frequency at the rate that it was set for.
    pub(super) fn response(&self, hertz: f64, rate: f64) -> Response {
        let delay = sample_delay(hertz, rate);
        (delay * self.forward_last + self.forward) / (delay * self.back + 1.0)
    }

    /// One sample through the shelf.
    #[inline]
    pub(super) fn process(&mut self, input: f64) -> f64 {
        let out =
            self.forward * input + self.forward_last * self.last_in - self.back * self.last_out;
        self.last_in = input;
        self.last_out = flushed(out);
        out
    }

    /// Back to rest.
    pub(super) fn reset(&mut self) {
        self.last_in = 0.0;
        self.last_out = 0.0;
    }
}
