// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scales and the scale types llamatron names: a scale runs upward from its root, and
//! each degree of it plays the note its shape gives, spelled as the root spells its half steps.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, spec};
use llamatron_strings::{errors, named};

use crate::fundamentals::tables::enums::SCALE_TYPES;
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
        let upper = name.to_ascii_uppercase();
        let (_, member, shape) = SCALE_TYPES.iter().find(|(known, _, _)| *known == upper)?;
        Some(ScaleType {
            name: member,
            shape,
        })
    }

    /// Every name a file may write a scale type as, aliases included, in Python's order.
    pub fn file_names() -> Vec<String> {
        SCALE_TYPES
            .iter()
            .map(|(name, _, _)| name.to_ascii_lowercase())
            .collect()
    }

    /// The name a file writes, lowercase, the member's own, so that an alias is written as its member.
    pub fn file_name(&self) -> String {
        self.name.to_ascii_lowercase()
    }

    pub fn get_shape(&self) -> &'static [i64] {
        self.shape
    }
}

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

    pub fn get_root(&self) -> &Note {
        &self.root
    }

    pub fn get_type(&self) -> ScaleType {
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
        let shape = self.kind.get_shape();
        let place = degree - FIRST_DEGREE + scale_notes;
        let octaves = place.div_euclid(shape.len() as i64);
        let index = place.rem_euclid(shape.len() as i64) as usize;
        let (name, octave) = self
            .root
            .spelled_half_step(octaves * HALF_STEPS_PER_OCTAVE + shape[index] + half_steps);
        Note::new(Spelling { name, octave }, expression)
    }
}
