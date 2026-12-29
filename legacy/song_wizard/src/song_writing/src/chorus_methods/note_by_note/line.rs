// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drawing a line note by note from the weights, and the check that keeps a line as surprising as it should be
//! (Pearce's information content; Gold and others 2019, liking highest a little below average complexity): each note's
//! surprise is minus the base-2 logarithm of its chance, in bits. A plain line averages a moderate number of bits and
//! has no note past the surprising mark; a hook's notes before its leap stay below a lower mark, so that its leap is
//! the one surprise. The bands are judgment, to be tuned by ear.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::note_by_note::weights::LineWeighingInputs;

/// A note this surprising or more is a surprise, in bits.
pub(crate) const SURPRISING_BITS: f64 = 4.0;
/// A hook's notes before its leap stay below this many bits.
pub(crate) const HOOK_LEAD_BITS: f64 = 3.5;
/// A plain line's notes average between these, in bits.
const PLAIN_LEAST_BITS: f64 = 2.0;
const PLAIN_MOST_BITS: f64 = 2.6;
/// How many times a line is drawn before the last draw is kept.
pub(crate) const TRIES: usize = 40;

/// Steps drawn for a line's first places, and each drawn note's surprise in bits.
pub(crate) struct DrawnSteps {
    pub(crate) steps: Vec<i64>,
    pub(crate) bits: Vec<f64>,
}

impl DrawnSteps {
    /// Whether a plain line's notes are as surprising as a plain line should be.
    pub(crate) fn is_plain(&self) -> bool {
        let Some(mean) = mean_of(&self.bits) else {
            return true;
        };
        (PLAIN_LEAST_BITS..=PLAIN_MOST_BITS).contains(&mean)
            && self.bits.iter().all(|bits| *bits < SURPRISING_BITS)
    }

    /// Whether every note is below a mark, in bits.
    pub(crate) fn is_below(&self, most: f64) -> bool {
        self.bits.iter().all(|bits| *bits < most)
    }
}

impl LineWeighingInputs<'_> {
    /// The steps already given, then drawn up to a place of the row.
    pub(crate) fn drawn_until(
        &self,
        given: &[i64],
        until: usize,
        generator: &mut MersenneTwister,
    ) -> DrawnSteps {
        let mut drawn = DrawnSteps { steps: given.to_vec(), bits: Vec::new() };
        while drawn.steps.len() < until.min(self.row.len()) {
            let (step, bits) = self.drawn_step(&drawn.steps, generator);
            drawn.steps.push(step);
            drawn.bits.push(bits);
        }
        drawn
    }

    /// A whole line from its first step, drawn until it is plain, or the last of the tries.
    pub(crate) fn plain_line(&self, first: i64, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let mut drawn = self.drawn_until(&[first], self.row.len(), generator);
        let mut tries = 1;
        while !drawn.is_plain() && tries < TRIES {
            drawn = self.drawn_until(&[first], self.row.len(), generator);
            tries += 1;
        }
        self.notes_of(&drawn.steps)
    }

    /// The row's notes on steps.
    pub(crate) fn notes_of(&self, steps: &[i64]) -> Vec<TuneNote> {
        self.row
            .iter()
            .zip(steps)
            .map(|((start, length), step)| TuneNote { start: *start, length: *length, step: *step })
            .collect()
    }

    /// The next step drawn by weight after the steps drawn, and its surprise in bits.
    fn drawn_step(&self, drawn: &[i64], generator: &mut MersenneTwister) -> (i64, f64) {
        let weighted = self.weighted_steps(drawn);
        let weights: Vec<f64> = weighted.iter().map(|(_, weight)| *weight).collect();
        let total: f64 = weights.iter().sum();
        let fallback = drawn.last().copied().unwrap_or(self.middle);
        if total <= 0.0 {
            return (fallback, SURPRISING_BITS);
        }
        let place = generator.choices_places(weights.len(), Some(&weights), 1)[0];
        let (step, weight) = weighted[place];
        (step, -(weight / total).log2())
    }
}

fn mean_of(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}
