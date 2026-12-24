// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scales and the scale types llamatron names: a scale runs upward from its root, and
//! each degree of it plays the note its shape gives.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_music_theory::constants::units::{HALF_STEPS_PER_OCTAVE, MINOR_THIRD};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, marks, messages, TemplateValue};

use crate::constants::problem_keys;
use crate::file::constants::file_format;
use crate::fundamentals::chord_text::ChordScale;
use crate::fundamentals::scale_types::MAJOR_SCALE_MODES;
use crate::fundamentals::tables::enums::{ScaleTypeEntry, SCALE_TYPES};
use crate::kinds::checked::CheckedKind;
use crate::schema::validation::{refused_unless, KnownNames};
use crate::values::note::{semitones_above_c, Note};

/// A scale type, by the member it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScaleType {
    name: &'static str,
    shape: &'static [i64],
}

impl ScaleType {
    /// The scale type a file's name names in any spelling a file may use, `Natural Minor` as `natural_minor`, aliases
    /// leading to their member.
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

    /// The shape of seven notes that gives the scale's notes a letter each: its own where it has seven, else that of the
    /// first scale type of seven notes that has each of its notes, or else of the first mode of the major scale that has
    /// all but one; none where neither is found.
    pub(crate) fn lettered_shape(&self) -> Option<&'static [i64]> {
        if self.shape.len() == SEVEN_NOTES {
            return Some(self.shape);
        }
        let modes = MAJOR_SCALE_MODES.iter().filter_map(|name| ScaleType::named(name)).collect();
        self.first_shape_without(NO_NOTES, ScaleType::seven_note_types())
            .or_else(|| self.first_shape_without(ONE_NOTE, modes))
    }

    /// The shape of the first of some scale types that is without so many of the scale's notes, natural minor and major
    /// tried before the types given, which are tried in their order.
    fn first_shape_without(&self, notes: usize, kinds: Vec<ScaleType>) -> Option<&'static [i64]> {
        let is_without =
            |shape: &[i64]| self.shape.iter().filter(|note| !shape.contains(note)).count() == notes;
        [ScaleTypeWords::MINOR, ScaleTypeWords::MAJOR]
            .into_iter()
            .filter_map(ScaleType::named)
            .chain(kinds)
            .map(|kind| kind.shape)
            .find(|shape| is_without(shape))
    }

    /// Whether the scale's third degree is a minor third above its root, as the minor modes' is.
    pub fn has_minor_third(&self) -> bool {
        self.shape.get(THIRD_PLACE) == Some(&MINOR_THIRD)
    }
}

/// A scale's notes by name from its root, such as "F G A Bb C D E"; empty for a root or kind that names none.
pub fn scale_notes(root: &str, kind: &str) -> String {
    let scale = ChordScale::new(root, kind).filter(|_| semitones_above_c(root).is_some());
    scale.map_or(String::new(), |scale| scale.note_names().join(marks::MSG_SCALE_NOTES_GAP))
}

/// A setting holding a scale type by name, such as a scale's type or the wizard's scale.
pub const SCALE_TYPE_KIND: CheckedKind<String> = CheckedKind::by(check_scale_type);

/// A scale type's name, read as the member name it means, so that 'natural minor' is NATURAL_MINOR.
fn check_scale_type(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let is_known = ScaleType::named(&value.as_written()).is_some();
    refused_unless(is_known, errors::ERR_UNKNOWN_SCALE_TYPE, || {
        vec![
            (file_format::FileLayout::KIND, TemplateValue::from(value)),
            (problem_keys::NAMES, ScaleType::file_names().join(messages::MSG_LIST_JOIN).into()),
        ]
    })
}

/// The scale type a file's name names, by any name a file may use for it, aliases included, capitals, the spaces
/// around it and spaces for underscores aside.
fn entry_named(name: &str) -> Option<&'static ScaleTypeEntry> {
    let member = name.trim().to_ascii_uppercase().replace(' ', "_");
    SCALE_TYPES.iter().find(|entry| entry.name() == member)
}

/// The notes of a seven-note scale, and the place of the third degree among them.
const SEVEN_NOTES: usize = 7;
/// How many of a scale's notes may be outside the scale of seven notes that gives it its letters: first none, then one.
const NO_NOTES: usize = 0;
const ONE_NOTE: usize = 1;
const THIRD_PLACE: usize = 2;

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

    /// How many half steps a note, by its MIDI number, lies above the root nearest below it, in whatever octave.
    pub fn half_steps_above_root(&self, midi: i64) -> i64 {
        (midi - self.root.midi_number()).rem_euclid(HALF_STEPS_PER_OCTAVE)
    }
}
