// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tune's notes: where each starts and how long it lasts, in eighth notes from the line's start, and its pitch as a
//! step of the major key's scale, counted from the key's first degree in octave 0, so that steps subtract to give
//! the size of a move in scale steps.

use crate::numeral::DEGREES_IN_A_SCALE;

/// A note of a tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TuneNote {
    pub start: usize,
    pub length: usize,
    pub step: i64,
}

impl TuneNote {
    /// The note's degree of the key, 1 to 7.
    pub fn degree(self) -> i64 {
        degree_of(self.step)
    }

    /// The note's octave.
    pub fn octave(self) -> i64 {
        self.step.div_euclid(DEGREES_IN_A_SCALE)
    }

    /// The eighth just after the note ends.
    pub fn end(self) -> usize {
        self.start + self.length
    }
}

/// The degree of the key, 1 to 7, a step stands on.
pub fn degree_of(step: i64) -> i64 {
    step.rem_euclid(DEGREES_IN_A_SCALE) + 1
}

/// The step of a degree, 1 to 7, in an octave.
pub fn step_of(degree: i64, octave: i64) -> i64 {
    octave * DEGREES_IN_A_SCALE + degree - 1
}
