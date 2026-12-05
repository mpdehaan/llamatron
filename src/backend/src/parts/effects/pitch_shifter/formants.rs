// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Vocalize's throat: three formant band-passes in parallel that impose a vowel on the shifted sound, morphing through
//! A, E, I, O and U as Vowel moves, every formant moved together by Size from a small throat to a big one.
//!
//! The formants are Peterson and Barney's average adult male vowels ("Control methods used in a study of the vowels",
//! JASA 1952, in the notes' Engines chapter, 7.1). The bands alternate in sign, as Klatt's parallel branch does, so
//! that two neighbors overlapping do not cancel.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::OCTAVE;

const FORMANTS: usize = 3;
/// Each vowel's formants, in hertz, in Vowel's order: A as in father, E as in bet, I as in beet, O as in bought, U as
/// in boot.
const VOWELS: [[f64; FORMANTS]; 5] = [
    [730.0, 1090.0, 2440.0],
    [530.0, 1840.0, 2480.0],
    [270.0, 2290.0, 3010.0],
    [570.0, 840.0, 2410.0],
    [300.0, 870.0, 2240.0],
];
/// The spans Vowel morphs across, one between each vowel and the next.
const MORPH_SPANS: usize = VOWELS.len() - 1;
/// Each formant's bandwidth in hertz, and its level and sign: the higher formants of a voice are quieter.
const BANDWIDTHS: [f64; FORMANTS] = [80.0, 90.0, 120.0];
const LEVELS: [f64; FORMANTS] = [1.0, -0.5, 0.25];
/// How high a formant may stand, as a share of the rate.
const HIGHEST_SHARE: f64 = 0.45;
/// How much louder the bank plays, since a band-pass passes only part of a broad sound.
const MAKE_UP: f64 = 2.0;

/// The three formant filters and where they stand.
pub(super) struct Throat {
    filters: [Svf; FORMANTS],
    coefficients: [SvfCoefficients; FORMANTS],
    rate: f64,
}

impl Throat {
    pub(super) fn new(rate: f64) -> Throat {
        let mut throat = Throat {
            filters: [Svf::default(); FORMANTS],
            coefficients: [SvfCoefficients::default(); FORMANTS],
            rate,
        };
        throat.shape(0.0, 0.0);
        throat
    }

    /// Stand at a place along the vowels, from 0 at A to 1 at U, with every formant moved by Size, in half steps: down
    /// for a big throat, up for a small one.
    pub(super) fn shape(&mut self, vowel: f64, size: f64) {
        let along = vowel.clamp(0.0, 1.0) * MORPH_SPANS as f64;
        let from = (along as usize).min(MORPH_SPANS - 1);
        let share = along - from as f64;
        let moved = OCTAVE.powf(-size / HALF_STEPS_PER_OCTAVE as f64);
        for formant in 0..FORMANTS {
            let low = VOWELS[from][formant].ln();
            let high = VOWELS[from + 1][formant].ln();
            let hertz = (low + (high - low) * share).exp() * moved;
            let hertz = hertz.min(HIGHEST_SHARE * self.rate);
            let damping = BANDWIDTHS[formant] * moved / hertz;
            self.coefficients[formant] =
                SvfCoefficients::new(integrator_gain(hertz, self.rate), damping);
        }
    }

    /// One sample through the formants, each at its level and sign, each band-pass passing its center whole.
    #[inline]
    pub(super) fn process(&mut self, input: f64) -> f64 {
        let mut sum = 0.0;
        for ((filter, section), level) in
            self.filters.iter_mut().zip(&self.coefficients).zip(LEVELS)
        {
            sum += level * section.damping * filter.process(input, section).band;
        }
        sum * MAKE_UP
    }

    pub(super) fn reset(&mut self) {
        self.filters = [Svf::default(); FORMANTS];
    }
}
