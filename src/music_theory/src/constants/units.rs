// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units every crate reckons in, each defined once: the half steps of an octave and of each interval, a hundred
//! percent, and the parts of time. A crate that reckons in another number type derives its own once from these.

/// The half steps of an octave, which are also the twelve pitch classes.
pub const HALF_STEPS_PER_OCTAVE: i64 = 12;
pub const QUARTERS_A_WHOLE_NOTE: i64 = 4;
/// A whole note's seconds at one quarter note a minute: four quarters of sixty seconds.
pub const WHOLE_NOTE_SECONDS_AT_ONE: i64 =
    QUARTERS_A_WHOLE_NOTE * llamatron_math::constants::units::SECONDS_A_MINUTE;

/// The intervals above a root, in half steps, by the names a musician gives them.
pub const MINOR_SECOND: i64 = 1;
pub const MAJOR_SECOND: i64 = 2;
pub const MINOR_THIRD: i64 = 3;
pub const MAJOR_THIRD: i64 = 4;
pub const PERFECT_FOURTH: i64 = 5;
pub const TRITONE: i64 = 6;
pub const PERFECT_FIFTH: i64 = 7;
pub const MINOR_SIXTH: i64 = 8;
pub const MAJOR_SIXTH: i64 = 9;
pub const MINOR_SEVENTH: i64 = 10;
pub const MAJOR_SEVENTH: i64 = 11;
/// A chord's flattened and raised fifth: the tritone's and the minor sixth's half steps, under the names a chord's
/// quality gives them.
pub const DIMINISHED_FIFTH: i64 = TRITONE;
/// A chord's raised fifth.
pub const AUGMENTED_FIFTH: i64 = MINOR_SIXTH;
