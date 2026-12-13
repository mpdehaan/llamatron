// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scales and the scale types llamatron names: a scale runs upward from its root, and
//! each degree of it plays the note its shape gives, spelled as the root spells its half steps.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, messages, TemplateValue};

use crate::constants::problem_keys;
use crate::file::constants::file_format;
use crate::fundamentals::tables::enums::{ScaleTypeEntry, SCALE_TYPES};
use crate::kinds::checked::CheckedKind;
use crate::schema::validation::{refused_unless, KnownNames};
use crate::values::note::Note;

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
        Some(ScaleType { name: entry.member(), shape: entry.shape() })
    }

    /// The name a page shows a file's scale type word by: its shorter name where it has one, otherwise its words.
    pub fn shown_name_of(name: &str) -> String {
        let short = entry_named(name).and_then(ScaleTypeEntry::short);
        short.map_or_else(|| as_words(name), str::to_string)
    }

    /// Every name a file may write a scale type as, aliases included, in Python's order.
    pub fn file_names() -> Vec<String> {
        SCALE_TYPES.iter().map(|entry| entry.name().to_ascii_lowercase()).collect()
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
            .map(|entry| ScaleType { name: entry.member(), shape: entry.shape() })
            .collect()
    }

    /// Whether the scale's third degree is a minor third above its root, as the minor modes' is.
    pub fn has_minor_third(&self) -> bool {
        self.shape.get(THIRD_PLACE) == Some(&MINOR_THIRD_HALF_STEPS)
    }
}

/// A setting holding a scale type by name, such as a scale's type or the wizard's scale.
pub const SCALE_TYPE_KIND: CheckedKind<String> = CheckedKind::by(check_scale_type);

/// A scale type's name, read as the member name it means, so that 'natural minor' is NATURAL_MINOR.
fn check_scale_type(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let member = value.as_written().trim().to_uppercase().replace(' ', "_");
    refused_unless(ScaleType::named(&member).is_some(), errors::ERR_UNKNOWN_SCALE_TYPE, || {
        vec![
            (file_format::FileLayout::KIND, TemplateValue::from(value)),
            (problem_keys::NAMES, ScaleType::file_names().join(messages::MSG_LIST_JOIN).into()),
        ]
    })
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
}
