// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tune's notes: where each starts and how long it lasts, in ticks from the line's start, and its pitch as a step of
//! the key's scale, counted from the key's first degree in octave 0, so that steps subtract to give the size of a move
//! in scale steps. A tick is a sixth of an eighth note, so that sixteenths, triplet eighths and triplet sixteenths all
//! fall on whole ticks: a funk chant among the sixteenths and a slow blues line in twelve-eight are written as played.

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

    /// The tick just after the note ends.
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

/// The MIDI note number of a step in a key whose first degree is a number of half steps above C, its scale's seven
/// degrees standing the shape's half steps above it, counting octaves as llamatron does, C3 being MIDI 36.
pub fn midi_of(step: i64, tonic_above_c: i64, shape: &[i64]) -> i64 {
    let octave = step.div_euclid(DEGREES_IN_A_SCALE);
    let place = (degree_of(step) - 1) as usize;
    let above = shape.get(place).copied().unwrap_or(0);
    octave * HALF_STEPS_IN_AN_OCTAVE + tonic_above_c + above
}

/// The ticks in an eighth note, a sixteenth, a triplet eighth (three in a beat) and a triplet sixteenth.
pub const TICKS_IN_AN_EIGHTH: usize = 6;
pub const TICKS_IN_A_SIXTEENTH: usize = 3;
pub const TICKS_IN_A_TRIPLET_EIGHTH: usize = 4;
pub const TICKS_IN_A_TRIPLET_SIXTEENTH: usize = 2;

/// A count of eighth notes in ticks.
pub const fn eighths(count: usize) -> usize {
    count * TICKS_IN_AN_EIGHTH
}

/// The half steps in an octave.
pub(crate) const HALF_STEPS_IN_AN_OCTAVE: i64 = 12;
