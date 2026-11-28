// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units the engine reckons in, each named once: the half steps of an octave, a hundred percent, the tempo a song
//! plays at until it says, and the seconds of a whole note at one quarter note a minute, which a tempo divides.

pub use llamatron_model::fundamentals::generated::intervals::HALF_STEPS_PER_OCTAVE;

/// A hundred percent, by which a percentage becomes a share.
pub const PERCENT: i128 = 100;
/// The tempo a song plays at where it names none, in quarter notes a minute.
pub const DEFAULT_TEMPO: i128 = llamatron_model::schema::generated::defaults::DEFAULT_TEMPO as i128;
/// A whole note's seconds at one quarter note a minute: four quarters of sixty seconds.
pub const WHOLE_NOTE_SECONDS_AT_ONE: i128 = 240;

/// The intervals above a root, in half steps, by the names a musician gives them.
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
