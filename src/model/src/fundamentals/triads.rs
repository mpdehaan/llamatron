// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The triad on a degree of a scale: how far its third and fifth are above its root, and its quality from them.

use llamatron_music_theory::constants::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, HALF_STEPS_PER_OCTAVE, MAJOR_THIRD, MINOR_THIRD,
    PERFECT_FIFTH,
};

use crate::file::constants::file_format::ChordQualityWords;

/// How many scale steps above a chord's root its third and its fifth are.
pub const THIRD_STEPS: i64 = 2;
pub const FIFTH_STEPS: i64 = 4;

/// How many half steps above a degree of a scale the degree a number of steps higher is.
pub fn half_steps_above(shape: &[i64], place: i64, steps: i64) -> i64 {
    let length = shape.len() as i64;
    let above = shape[((place + steps) % length) as usize];
    (above - shape[place as usize]).rem_euclid(HALF_STEPS_PER_OCTAVE)
}

/// A triad's quality from the half steps of its third and its fifth over its root.
pub fn triad_quality(third: i64, fifth: i64) -> &'static str {
    if third == MINOR_THIRD && fifth == PERFECT_FIFTH {
        return ChordQualityWords::MINOR;
    }
    if third == MINOR_THIRD && fifth == DIMINISHED_FIFTH {
        return ChordQualityWords::DIMINISHED;
    }
    if third == MAJOR_THIRD && fifth == AUGMENTED_FIFTH {
        return ChordQualityWords::AUGMENTED;
    }
    ChordQualityWords::MAJOR
}
