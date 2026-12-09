// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units the engine reckons in, each named once: the half steps of an octave, a hundred percent, the tempo a song
//! plays at until it says, and the seconds of a whole note at one quarter note a minute, which a tempo divides.

use llamatron_math::constants::units;

/// A hundred percent, by which a percentage becomes a share, the percentage that leaves a value as it is, and the
/// quarter notes of a whole note, in the exact numbers the engine reckons in; and the seconds of a minute, in its
/// seconds.
pub const PERCENT: i128 = units::PERCENT as i128;
pub const UNCHANGED_PERCENT: i128 = units::UNCHANGED_PERCENT as i128;
pub const QUARTERS_A_WHOLE_NOTE: i128 =
    llamatron_music_theory::constants::units::QUARTERS_A_WHOLE_NOTE as i128;
pub const SECONDS_A_MINUTE: f64 = units::SECONDS_A_MINUTE as f64;
/// The two halves a thing is cut into, in the exact numbers the engine reckons in.
pub const HALVES: i128 = units::HALVES as i128;
/// A percentage of a value, such as a scene's tempo of its song's.
pub fn percent_of(
    value: llamatron_math::Rational,
    percent: llamatron_math::Rational,
) -> llamatron_math::Rational {
    value * percent / llamatron_math::Rational::whole(PERCENT)
}

/// The tempo a song plays at where it names none, in quarter notes a minute.
pub const DEFAULT_TEMPO: i128 = llamatron_model::schema::tables::defaults::DEFAULT_TEMPO as i128;
/// A whole note's seconds at one quarter note a minute: four quarters of sixty seconds.
pub const WHOLE_NOTE_SECONDS_AT_ONE: i128 = QUARTERS_A_WHOLE_NOTE * units::SECONDS_A_MINUTE as i128;

/// The seconds a length in whole notes lasts at a tempo in quarter notes a minute.
pub fn seconds_at(
    length: llamatron_math::Rational,
    tempo: llamatron_math::Rational,
) -> llamatron_math::Rational {
    length * llamatron_math::Rational::whole(WHOLE_NOTE_SECONDS_AT_ONE) / tempo
}
/// The milliseconds a whole note lasts at one beat a minute, four beats of sixty thousand; a tempo is read to a thousandth
/// of a beat a minute.
const MILLISECONDS_PER_WHOLE_NOTE_AT_ONE_BEAT_A_MINUTE: i128 = 240_000;
const TEMPO_DENOMINATOR: i128 = 1000;

/// A time in milliseconds as a share of a whole note at a tempo, a whole note lasting four beats.
pub fn milliseconds_as_whole_notes(
    milliseconds: i64,
    tempo: llamatron_math::Rational,
) -> llamatron_math::Rational {
    use llamatron_math::Rational;
    Rational::whole(milliseconds as i128) * tempo.limit_denominator(TEMPO_DENOMINATOR)
        / Rational::whole(MILLISECONDS_PER_WHOLE_NOTE_AT_ONE_BEAT_A_MINUTE)
}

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
/// A chord's flattened and raised fifth: the tritone's and the minor sixth's half steps, under the names a chord's
/// quality gives them.
pub const DIMINISHED_FIFTH: i64 = TRITONE;
/// A chord's raised fifth.
pub const AUGMENTED_FIFTH: i64 = MINOR_SIXTH;

/// The song's draws, AD to HD, and the kinds of statement a step holds.
pub const DRAW_COUNT: usize = 8;
pub const STATEMENT_KINDS: usize = 3;
