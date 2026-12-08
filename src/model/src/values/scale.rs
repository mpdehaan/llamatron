// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scales and the scale types llamatron names: a scale runs upward from its root, and
//! each degree of it plays the note its shape gives, spelled as the root spells its half steps.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, spec};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, named};

use crate::fundamentals::tables::enums::{ScaleTypeEntry, SCALE_TYPES};
use crate::values::note::{Expression, Note, Spelling};
use crate::values::tables::note::FIRST_DEGREE;
use crate::ValueError;

/// A scale type, by the member it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScaleType {
    name: &'static str,
    shape: &'static [i64],
}

impl ScaleType {
    /// The scale type a file's name names, lowercase as a file writes it (`harmonic_minor`), aliases leading to their member.
    pub fn named(name: &str) -> Option<ScaleType> {
        let entry = entry_named(name)?;
        Some(ScaleType {
            name: entry.member(),
            shape: entry.shape(),
        })
    }

    /// The name a page shows a file's scale type word by: its shorter name where it has one, otherwise its words.
    pub fn shown_name_of(name: &str) -> String {
        let short = entry_named(name).and_then(ScaleTypeEntry::short);
        short.map_or_else(|| as_words(name), str::to_string)
    }

    /// Every name a file may write a scale type as, aliases included, in Python's order.
    pub fn file_names() -> Vec<String> {
        SCALE_TYPES
            .iter()
            .map(|entry| entry.name().to_ascii_lowercase())
            .collect()
    }

    /// The name a file writes, lowercase, the member's own, so that an alias is written as its member.
    pub fn file_name(&self) -> String {
        self.name.to_ascii_lowercase()
    }

    pub fn shape(&self) -> &'static [i64] {
        self.shape
    }

    /// Every scale type of seven notes, each member once and no alias, in the table's order: the scales whose
    /// degrees a chord numeral can name.
    pub fn seven_note_types() -> Vec<ScaleType> {
        SCALE_TYPES
            .iter()
            .filter(|entry| entry.is_member() && entry.shape().len() == SEVEN_NOTES)
            .map(|entry| ScaleType {
                name: entry.member(),
                shape: entry.shape(),
            })
            .collect()
    }

    /// Whether the scale's third degree is a minor third above its root, as the minor modes' is.
    pub fn has_minor_third(&self) -> bool {
        self.shape.get(THIRD_PLACE) == Some(&MINOR_THIRD_HALF_STEPS)
    }
}

/// The notes of a seven-note scale, the place of the third degree among them, and a minor third in half steps.
/// The scale type a file's name names, by any name a file may use for it, aliases included.
fn entry_named(name: &str) -> Option<&'static ScaleTypeEntry> {
    let upper = name.to_ascii_uppercase();
    SCALE_TYPES.iter().find(|entry| entry.name() == upper)
}

const SEVEN_NOTES: usize = 7;
const THIRD_PLACE: usize = 2;
const MINOR_THIRD_HALF_STEPS: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    root: Note,
    kind: ScaleType,
}

/// A degree of a scale, moved some of the scale's notes along it and then some half steps.
#[derive(Clone, Copy, Debug)]
pub struct DegreeMoved {
    pub degree: i64,
    pub scale_notes: i64,
    pub half_steps: i64,
}

impl Scale {
    pub fn new(root: Note, kind: ScaleType) -> Scale {
        Scale { root, kind }
    }

    pub fn root(&self) -> &Note {
        &self.root
    }

    pub fn scale_type(&self) -> ScaleType {
        self.kind
    }

    /// The note a degree of the scale plays, moved along the scale and then by half steps.
    pub fn note_at(&self, moved: DegreeMoved, expression: Expression) -> Result<Note, ValueError> {
        let DegreeMoved {
            degree,
            scale_notes,
            half_steps,
        } = moved;
        if degree < FIRST_DEGREE {
            return Err(ValueError(named(
                errors::ERR_BAD_DEGREE,
                &[
                    (file_format::StatementPart::VALUE, degree.into()),
                    (spec::LOWEST, FIRST_DEGREE.into()),
                ],
            )));
        }
        let shape = self.kind.shape();
        let place = degree - FIRST_DEGREE + scale_notes;
        let octaves = place.div_euclid(shape.len() as i64);
        let index = place.rem_euclid(shape.len() as i64) as usize;
        let (name, octave) = self
            .root
            .spelled_half_step(octaves * HALF_STEPS_PER_OCTAVE + shape[index] + half_steps);
        Note::new(Spelling { name, octave }, expression)
    }
}
