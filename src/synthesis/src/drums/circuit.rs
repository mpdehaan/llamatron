// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the drums after the 1983 machine's circuits share: a strike rendered at four times the rate, a fall that speeds
//! up until it stops, and a rounded triangle.

use super::{DrumHitInputs, PhaseAccumulator};
use crate::dsp::oversample::Halfband;
use crate::dsp::DECIBEL_BASE;

/// How many halfbands a hit is brought down through, each halving its rate.
const HALFBANDS: usize = 2;
const FASTER: f64 = 4.0;
const PAIR: usize = 2;

/// How much louder white noise is drawn at the high rate, so that as much of it is left in the band heard.
pub(super) const NOISE_GAIN: f64 = 2.0;

/// How unlike a rounded triangle's two sides are.
const LEAN: f64 = 0.08;
const DECIBELS_A_TENFOLD: f64 = 20.0;

/// The capacitor's level below which the transistor it opens is shut, of where it starts.
const SHUT: f64 = 0.23;

/// A strike at the high rate.
pub(super) fn faster(strike: &DrumHitInputs) -> DrumHitInputs {
    DrumHitInputs { rate: strike.rate * FASTER, ..*strike }
}

/// A hit brought down from the high rate.
pub(super) fn brought_down(mut hit: Vec<f64>) -> Vec<f64> {
    for _ in 0..HALFBANDS {
        let mut halfband = Halfband::default();
        hit = hit
            .as_chunks::<PAIR>()
            .0
            .iter()
            .map(|[first, second]| halfband.down(*first, *second))
            .collect();
    }
    hit
}

/// A level that stays full for a time, then falls faster and faster until it stops.
#[derive(Clone, Copy)]
pub(super) struct HeldFall {
    pub(crate) hold: f64,
    pub(crate) time: f64,
}

impl HeldFall {
    pub(super) fn level(&self, seconds: f64) -> f64 {
        if seconds < self.hold {
            return 1.0;
        }
        let charge = (-(seconds - self.hold) / self.time).exp();
        ((charge - SHUT) / (1.0 - SHUT)).max(0.0)
    }

    pub(super) fn ends(&self) -> f64 {
        self.hold - self.time * SHUT.ln()
    }
}

/// A triangle rounded by a pair of diodes, a little unlike on its two sides.
pub(super) fn rounded_triangle(phase: &mut PhaseAccumulator, hertz: f64, push: f64) -> f64 {
    let triangle = std::f64::consts::FRAC_2_PI * phase.next(hertz).sin().asin();
    ((triangle * push + LEAN).tanh() - LEAN.tanh()) / push.tanh()
}

pub(super) fn decibel_gain(decibels: f64) -> f64 {
    DECIBEL_BASE.powf(decibels / DECIBELS_A_TENFOLD)
}
