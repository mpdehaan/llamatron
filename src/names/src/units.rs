// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units every crate reckons in, each defined once: the half steps of an octave, a hundred percent, and the
//! parts of time. A crate that reckons in another number type derives its own once from these.

/// The half steps of an octave, which are also the twelve pitch classes.
pub const HALF_STEPS_PER_OCTAVE: i64 = 12;
/// A hundred percent, by which a percentage becomes a share.
pub const PERCENT: i64 = 100;
/// The percentage that leaves a value as it is, such as a velocity, a shape or a tempo.
pub const UNCHANGED_PERCENT: i64 = PERCENT;
/// The milliseconds of a second, the seconds of a minute, and the quarter notes of a whole note.
pub const MILLISECONDS_A_SECOND: i64 = 1000;
pub const SECONDS_A_MINUTE: i64 = 60;
pub const QUARTERS_A_WHOLE_NOTE: i64 = 4;
