// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units every crate reckons in, each defined once: the half steps of an octave, a hundred percent, and the
//! parts of time. A crate that reckons in another number type derives its own once from these.

/// A hundred percent, by which a percentage becomes a share.
pub const PERCENT: i64 = 100;
/// The percentage that leaves a value as it is, such as a velocity, a shape or a tempo.
pub const UNCHANGED_PERCENT: i64 = PERCENT;
/// The milliseconds of a second, the seconds of a minute, and the quarter notes of a whole note.
pub const MILLISECONDS_A_SECOND: i64 = 1000;
pub const SECONDS_A_MINUTE: i64 = 60;
/// The two halves a thing is cut into, by which a length is divided to take its half or find its middle.
pub const HALVES: usize = 2;
/// The two neighbors of a pair, such as the width of a window over a list that compares each item with the next.
pub const PAIR: usize = 2;
