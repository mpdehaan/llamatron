// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a scale, each declared once, and where they stand in the file's order: its root among the note
//! names and its type among the scale types.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, fill, labels, messages, named, TemplateValue};

use crate::constants::tabs;
use crate::file::constants::file_format::ScaleWords;
use crate::kinds::checked::CheckedKind;
use crate::objects::row_choices::{choice_of, ChoiceNaming};
use crate::objects::scale::pickers::{kind_pages, root_keyboard};
use crate::objects::scale::NamedScale;
use crate::schema::validation::{refused_unless, KnownNames};
use crate::values::note::semitones_above_c;
use crate::values::scale::{scale_notes, ScaleType, SCALE_TYPE_KIND};
use crate::values::tables::note::{FLAT_NAMES, SHARP_NAMES};

/// A scale's root: a note's name. A scale is never without it, so it is written whenever set.
pub static ROOT: Setting<CheckedKind<String>> =
    Setting::optional(ScaleWords::ROOT, labels::MSG_ROOT_LABEL, CheckedKind::by(check_root))
        .drawn(ControlKind::Chosen);
/// A scale's type, by its name in the file. A scale is never without it, so it is written whenever set.
pub static KIND: Setting<CheckedKind<String>> =
    Setting::optional(ScaleWords::TYPE, labels::MSG_KIND_LABEL, SCALE_TYPE_KIND)
        .drawn(ControlKind::Chosen);

/// A scale's settings in the file's order, its root, then its type, which its page's one tab shows under its name.
pub(crate) fn scale_layout() -> ObjectLayout<NamedScale> {
    ObjectLayout::column(
        tabs::NO_TAB,
        vec![
            ObjectSetting::of(&ROOT)
                .offering(root_names)
                .titled(messages::MSG_ROOT_TITLE.to_string())
                .grouped(root_keyboard),
            ObjectSetting::of(&KIND)
                .offering(scale_types)
                .titled_by(kind_title)
                .grouped(kind_pages)
                .detailed_by(kind_notes),
        ],
    )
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
