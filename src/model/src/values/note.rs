// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Notes and rests: the immutable sounds a clip is made of.
//!
//! A note is a spelled pitch, `C#4`, with a length in whole notes or none (the clip's note length then applies), a velocity
//! or none, and whether it glides into the next; enharmonic spellings compare equal, as do notes whatever their velocity or
//! glide, by their MIDI number and length alone.

use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Number;
use llamatron_midi::{MAX_MIDI_NUMBER, MAX_VELOCITY, MIN_MIDI_NUMBER, MIN_VELOCITY};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, named, reprs, TemplateValue};

use crate::file::constants::file_format;
use crate::values::tables::note::{FLAT_NAMES, FLAT_SIGN, SEMITONES_ABOVE_C, SHARP_NAMES};

/// The lowest octave a note is written in.
pub const MIN_OCTAVE: i64 = 0;
/// The highest octave a note is written in.
pub const MAX_OCTAVE: i64 = 10;
/// The octave a melodic note is entered in, until a set chooses another.
pub const DEFAULT_OCTAVE: i64 = 5;
/// The octave a drum note is entered in, until a set chooses another.
pub const DEFAULT_DRUM_OCTAVE: i64 = 3;
/// The least a velocity is scaled to, as a percent.
pub(crate) const MIN_VELOCITY_PERCENT: i64 = 0;
/// The most a velocity is scaled to, as a percent.
pub(crate) const MAX_VELOCITY_PERCENT: i64 = 200;

/// A number as Python's repr writes it, for a message.
pub(crate) fn number_value(number: &Number) -> TemplateValue {
    match number {
        Number::Whole(whole) => TemplateValue::Whole(*whole as i64),
        Number::Float(float) => TemplateValue::Float(*float),
        Number::Exact(rational) => TemplateValue::Text(named(
            reprs::REPR_RATIONAL,
            &[
                (fill::NUMERATOR, (rational.numerator()).to_string().into()),
                (fill::DENOMINATOR, (rational.denominator()).to_string().into()),
            ],
        )),
    }
}

/// Check that a length is a finite number of whole notes above zero.
pub(crate) fn checked_length(length: Number) -> Result<Number, ValueError> {
    if length.is_finite() && length > Number::Whole(0) {
        return Ok(length);
    }
    Err(ValueError::new(named(errors::ERR_BAD_LENGTH, &[(fill::VALUE, number_value(&length))])))
}

/// The half steps a spelling is above C, or None for a name the program does not know.
pub fn semitones_above_c(name: &str) -> Option<i64> {
    lookup(SEMITONES_ABOVE_C, &name).copied()
}

/// The octave a MIDI number is in as a spelling writes it: Cb is in the octave over that of the B it sounds as.
pub(crate) fn spelled_octave(name: &str, key: i64) -> i64 {
    (key - semitones_above_c(name).unwrap_or(0)).div_euclid(HALF_STEPS_PER_OCTAVE)
}

/// The static spelling a name is, so that a note holds no text of its own.
fn known_name(name: &str) -> Option<&'static str> {
    SEMITONES_ABOVE_C.iter().find(|(known, _)| *known == name).map(|(known, _)| *known)
}

/// A spelled pitch with a length, a velocity and a glide.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    name: &'static str,
    octave_number: i64,
    length: Option<Number>,
    velocity: Option<i64>,
    glide: bool,
    midi_number: i64,
}

impl PartialEq for Note {
    /// By pitch and length alone, as Python's Note compares.
    fn eq(&self, other: &Note) -> bool {
        self.midi_number == other.midi_number && self.length == other.length
    }
}

fn checked_velocity(velocity: Option<i64>) -> Result<Option<i64>, ValueError> {
    match velocity {
        Some(value) if !(MIN_VELOCITY..=MAX_VELOCITY).contains(&value) => {
            Err(ValueError::new(named(
                errors::ERR_BAD_VELOCITY,
                &[
                    (file_format::StatementPart::VALUE, value.into()),
                    (fill::LOWEST, MIN_VELOCITY.into()),
                    (fill::HIGHEST, MAX_VELOCITY.into()),
                ],
            )))
        }
        _ => Ok(velocity),
    }
}

/// How a note is spelled: its name, such as C# or Db, and its octave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spelling<'n> {
    pub name: &'n str,
    pub octave: i64,
}

/// Why no note can be made: a value refused, in the words that say why, or a note outside the MIDI range, by its
/// spelling and the number it would have, which `note_error_text` words, naming the note as the pages do.
#[derive(Clone, Debug, PartialEq)]
pub enum NoteError {
    Value(ValueError),
    OutsideMidi { spelling: Spelling<'static>, number: i64 },
}

impl From<ValueError> for NoteError {
    /// A value refused, such as a length or an octave.
    fn from(error: ValueError) -> NoteError {
        NoteError::Value(error)
    }
}

/// How a note is played: for how long, how hard, and whether it glides to the next. A note made only for its pitch
/// has none of the three.
#[derive(Clone, Copy, Debug, Default)]
pub struct Expression {
    pub length: Option<Number>,
    pub velocity: Option<i64>,
    pub glide: bool,
}

impl Note {
    /// The note a spelling names, played with an expression, or what is wrong with either.
    pub fn new(spelling: Spelling<'_>, expression: Expression) -> Result<Note, NoteError> {
        let Spelling { name, octave: octave_number } = spelling;
        let Expression { length, velocity, glide } = expression;
        let length = length.map(checked_length).transpose()?;
        let velocity = checked_velocity(velocity)?;
        let Some(name) = known_name(name) else {
            return Err(ValueError::new(named(
                errors::ERR_BAD_NOTE_NAME,
                &[(fill::VALUE, name.into())],
            ))
            .into());
        };
        if !(MIN_OCTAVE..=MAX_OCTAVE).contains(&octave_number) {
            return Err(ValueError::new(named(
                errors::ERR_NOTE_BAD_OCTAVE,
                &[
                    (file_format::StatementPart::VALUE, octave_number.into()),
                    (fill::LOWEST, MIN_OCTAVE.into()),
                    (fill::HIGHEST, MAX_OCTAVE.into()),
                ],
            ))
            .into());
        }
        let midi_number =
            octave_number * HALF_STEPS_PER_OCTAVE + semitones_above_c(name).unwrap_or(0);
        if !(MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&midi_number) {
            let spelling = Spelling { name, octave: octave_number };
            return Err(NoteError::OutsideMidi { spelling, number: midi_number });
        }
        Ok(Note { name, octave_number, length, velocity, glide, midi_number })
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn octave_number(&self) -> i64 {
        self.octave_number
    }

    pub fn midi_number(&self) -> i64 {
        self.midi_number
    }

    /// The name and octave of the note some half steps away, spelled with flats if this note's name has one, else sharps.
    pub fn spelled_half_step(&self, steps: i64) -> (&'static str, i64) {
        let names = if self.name.ends_with(FLAT_SIGN) { FLAT_NAMES } else { SHARP_NAMES };
        let moved = self.midi_number + steps;
        (
            names[moved.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
            moved.div_euclid(HALF_STEPS_PER_OCTAVE),
        )
    }

    /// The note some half steps higher, or lower for a negative count, spelled as spelled_half_step spells it.
    pub fn half_step(&self, steps: i64) -> Result<Note, NoteError> {
        let (name, octave_number) = self.spelled_half_step(steps);
        let midi_number = self.midi_number + steps;
        if !(MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&midi_number) {
            let spelling = Spelling { name, octave: octave_number };
            let expression =
                Expression { length: self.length, velocity: self.velocity, glide: self.glide };
            return Note::new(spelling, expression);
        }
        Ok(Note { name, octave_number, midi_number, ..*self })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_keeps_its_spelling_and_steps_in_its_own_accidentals() {
        let (middle_octave, lower_octave, whole_step) = (4, 3, 2);
        let (d_flat_number, b_sharp_number) = (49, 48);
        let d_flat =
            Note::new(Spelling { name: "Db", octave: middle_octave }, Expression::default())
                .unwrap();
        assert_eq!(d_flat.midi_number(), d_flat_number);
        assert_eq!(d_flat.half_step(whole_step).unwrap().name(), "Eb");
        assert_eq!(
            Note::new(Spelling { name: "C#", octave: middle_octave }, Expression::default())
                .unwrap(),
            d_flat
        );
        let b_sharp =
            Note::new(Spelling { name: "B#", octave: lower_octave }, Expression::default())
                .unwrap();
        assert_eq!(b_sharp.midi_number(), b_sharp_number);
        assert!(Note::new(Spelling { name: "H", octave: middle_octave }, Expression::default())
            .is_err());
    }
}
