// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a scale and of a groove, each declared once, and where they stand in the file's order: a scale's
//! root among the note names and its type among the scale types, a groove's cells and how long each is.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::listed_word::ListedWordKind;
use llamatron_core::editing::kinds::whole_list::WholeListKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_strings::{errors, fill, labels, legends, messages, named, TemplateValue};

use crate::file::constants::file_format::{GrooveWords, ScaleWords};
use crate::kinds::checked::CheckedKind;
use crate::objects::named::{Groove, NamedScale};
use crate::objects::row_choices::{choice_of, ChoiceNaming};
use crate::objects::scale_pickers::{kind_pages, root_keyboard};
use crate::schema::validation::{refused_unless, KnownNames};
use crate::values::note::semitones_above_c;
use crate::values::scale::{scale_notes, ScaleType, SCALE_TYPE_KIND};
use crate::values::tables::note::{FLAT_NAMES, SHARP_NAMES};

/// The most a groove's cell is pulled early, as a percent.
const MIN_GROOVE_AMOUNT: i64 = -50;
/// The most a groove's cell is pushed late, as a percent.
pub const MAX_GROOVE_AMOUNT: i64 = 50;
/// The fewest cells a groove has.
pub const MIN_GROOVE_CELLS: i64 = 1;
/// The most cells a groove has.
pub const MAX_GROOVE_CELLS: i64 = 32;

/// How long a groove's cell is where the groove leaves it out.
const DEFAULT_CELL_LENGTH: &str = "1/16";

/// The lengths a groove's cell may be, as the file writes them, shortest first.
const CELL_LENGTHS: &[&str] = &["1/32", DEFAULT_CELL_LENGTH, "1/8", "1/4"];

/// A scale's root: a note's name. A scale is never without it, so it is written whenever set.
pub static ROOT: Setting<CheckedKind<String>> =
    Setting::optional(ScaleWords::ROOT, labels::MSG_ROOT_LABEL, CheckedKind::by(check_root))
        .drawn(ControlKind::Chosen);
/// A scale's type, by its name in the file. A scale is never without it, so it is written whenever set.
pub static KIND: Setting<CheckedKind<String>> =
    Setting::optional(ScaleWords::TYPE, labels::MSG_KIND_LABEL, SCALE_TYPE_KIND)
        .drawn(ControlKind::Chosen);
/// A groove's cells, each moving its step by a share of the cell in percent.
pub static CELLS: Setting<WholeListKind> = Setting::optional(
    GrooveWords::CELLS,
    labels::MSG_AMOUNT_ROW_LABEL,
    WholeListKind::counted(
        (MIN_GROOVE_CELLS as usize, MAX_GROOVE_CELLS as usize),
        MIN_GROOVE_AMOUNT,
        MAX_GROOVE_AMOUNT,
    ),
)
.error_text(errors::ERR_BAD_GROOVE_CELLS);
/// How long a groove's cell is, in whole notes.
pub static CELL_LENGTH: Setting<ListedRationalKind> = Setting::new(
    GrooveWords::CELL_LENGTH,
    legends::MSG_CELL_LENGTH_WHAT,
    ListedRationalKind::read_by(ListedWordKind::as_written(CELL_LENGTHS), |word| {
        Rational::parse(word).ok()
    }),
)
.defaulting_to(DEFAULT_CELL_LENGTH);

/// A scale's settings in the file's order: its root, then its type.
pub(crate) fn scale_layout() -> ObjectLayout<NamedScale> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&ROOT)
            .offering(root_names)
            .titled(messages::MSG_ROOT_TITLE.to_string())
            .grouped(root_keyboard),
        ObjectSetting::of(&KIND)
            .offering(scale_types)
            .titled_by(kind_title)
            .grouped(kind_pages)
            .detailed_by(kind_notes),
    ])
}

/// A groove's settings in the file's order: its cells, then how long each is.
pub(crate) fn groove_layout() -> ObjectLayout<Groove> {
    ObjectLayout::filed(vec![ObjectSetting::of(&CELLS), ObjectSetting::of(&CELL_LENGTH)])
}

/// The notes a scale may start on, spelled with sharps, then those spelled with flats.
fn root_names(_scale: &NamedScale, _around: &()) -> Vec<LabeledChoice> {
    let flats = FLAT_NAMES.iter().filter(|name| !SHARP_NAMES.contains(name));
    let names = SHARP_NAMES.iter().chain(flats);
    names.map(|name| choice_of(name, ChoiceNaming::AsWritten)).collect()
}

/// The scale types, by their names in the file, each shown in words, and by its shorter name in a narrow place.
fn scale_types(_scale: &NamedScale, _around: &()) -> Vec<LabeledChoice> {
    let kinds = ScaleType::file_names();
    let choice = |kind: &String| {
        choice_of(kind, ChoiceNaming::Words).with_short(ScaleType::shown_name_of(kind))
    };
    kinds.iter().map(choice).collect()
}

/// The title of a scale's Kind picker, naming the scale's root.
fn kind_title(scale: &NamedScale, _around: &()) -> String {
    named(messages::MSG_KIND_TITLE, &[(fill::ROOT, scale.get(&ROOT).as_str().into())])
}

/// What a kind of scale gives from the scale's root, such as "C dorian: C D Eb F G A Bb".
fn kind_notes(scale: &NamedScale, _around: &(), kind: &str) -> String {
    let root = scale.get(&ROOT);
    let words = [
        (fill::ROOT, root.as_str().into()),
        (fill::KIND, ScaleType::shown_name_of(kind).as_str().into()),
        (fill::NOTES, scale_notes(&root, kind).as_str().into()),
    ];
    named(messages::MSG_SCALE_NOTES_DETAIL, &words)
}

/// A scale's root: a note's name.
fn check_root(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    refused_unless(
        value.as_str().is_some_and(|root| semitones_above_c(root).is_some()),
        errors::ERR_EXPECTED_ROOT_NOTE,
        || vec![(ScaleWords::ROOT, TemplateValue::from(value))],
    )
}
