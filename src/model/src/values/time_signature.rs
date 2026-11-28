// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Time signatures, like 4/4 or 6/8 (the Python model/values/time_signature.py): how many beats make a bar, and which note
//! counts as a beat.

use llamatron_math::Rational;
use llamatron_names::characters;
use llamatron_names::{file_format, spec, words};
use llamatron_strings::{errors, named};

use crate::values::generated::time_signature::{
    COMPOUND_GROUP, MAX_BEATS, MIN_BEATS, SMALLEST_COMPOUND, UNITS, UNITS_LISTED,
};
use crate::ValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeSignature {
    beats: i64,
    unit: i64,
}

/// The beats and unit a text writes, like 6/8, or None for any other text.
fn parsed(text: &str) -> Option<(i64, i64)> {
    let (beats, unit) = text.split_once(characters::FRACTION_SLASH)?;
    if beats.is_empty()
        || unit.is_empty()
        || !beats
            .chars()
            .chain(unit.chars())
            .all(|digit| digit.is_ascii_digit())
    {
        return None;
    }
    let (beats, unit) = (beats.parse().ok()?, unit.parse().ok()?);
    ((MIN_BEATS..=MAX_BEATS).contains(&beats) && UNITS.contains(&unit)).then_some((beats, unit))
}

/// The beats of common time and the note that counts as its beat, a quarter.
const COMMON_BEATS: i64 = 4;
const COMMON_UNIT: i64 = 4;

impl TimeSignature {
    /// Common time, 4/4, what a song or a file that names no time signature, or a wrong one, plays in.
    pub const COMMON: TimeSignature = TimeSignature {
        beats: COMMON_BEATS,
        unit: COMMON_UNIT,
    };

    pub fn new(beats: i64, unit: i64) -> Result<TimeSignature, ValueError> {
        TimeSignature::from_text(&format!("{beats}/{unit}"))
    }

    pub fn from_text(text: &str) -> Result<TimeSignature, ValueError> {
        let Some((beats, unit)) = parsed(text) else {
            return Err(ValueError(named(
                errors::ERR_BAD_TIME_SIGNATURE,
                &[
                    (spec::LOWEST, MIN_BEATS.into()),
                    (spec::HIGHEST, MAX_BEATS.into()),
                    (words::UNITS, UNITS_LISTED.into()),
                    (file_format::StatementPart::VALUE, text.into()),
                ],
            )));
        };
        Ok(TimeSignature { beats, unit })
    }

    pub fn get_beats(&self) -> i64 {
        self.beats
    }

    pub fn get_unit(&self) -> i64 {
        self.unit
    }

    pub fn to_text(&self) -> String {
        format!("{}/{}", self.beats, self.unit)
    }

    /// Whether the beat is a dotted note, as in 6/8, where the bar is counted in two.
    pub fn is_compound(&self) -> bool {
        self.beats >= SMALLEST_COMPOUND && self.beats % COMPOUND_GROUP == 0
    }

    pub fn beat_length(&self) -> Rational {
        let notes = if self.is_compound() {
            COMPOUND_GROUP
        } else {
            1
        };
        Rational::new(notes as i128, self.unit as i128)
    }

    pub fn bar_length(&self) -> Rational {
        Rational::new(self.beats as i128, self.unit as i128)
    }

    /// Whether a time from a bar's start falls exactly on a beat.
    pub fn starts_a_beat(&self, time: Rational) -> bool {
        (time / self.beat_length()).is_whole()
    }
}
