// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a sound's values and writes them as text, and builds its choices and arpeggio.

use llamatron_backend::parts::{Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, marks, named, shown, synths};

use crate::document::settings::named_in;
use crate::fields::controls::number::Strides;
use crate::fields::field::{ChoiceField, Field};
use crate::playback::instrument_sound::{PartList, Sound};
use crate::tables::sounds::offered_types;

pub(super) fn glides_on(sound: &Sound) -> bool {
    sound.value(spec::GLIDES).is_true()
}

pub(super) fn text(value: &Data) -> String {
    value.as_str().unwrap_or("").to_string()
}

pub(super) fn flag(value: &Data) -> bool {
    value.is_true()
}

pub(super) const NOT_A_NAME: char = '(';

pub(super) fn listed_types(part: &str) -> Vec<(&'static str, String)> {
    sorted_by_name(offered_types(part))
}

/// The types of a part that an instrument offers: kits on a kit track, drums on a drum track, everything else on another,
/// and the type that it has.
pub(super) fn sound_types(sound: &Sound, part: &str) -> Vec<(&'static str, String)> {
    let mut types = listed_types(part);
    if part == spec::OSCILLATORS {
        let current = sound.part_type(part);
        types.retain(|(kind, _)| *kind == current || sound.offers(kind));
    }
    types
}

/// Types in the order of their names, after any that is not a name, such as (none).
pub(in crate::pages::set) fn sorted_by_name(
    types: Vec<(&'static str, &str)>,
) -> Vec<(&'static str, String)> {
    let mut sorted: Vec<(&'static str, String)> = types
        .into_iter()
        .map(|(kind, name)| (kind, name.to_string()))
        .collect();
    sorted.sort_by_key(|(_, name)| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
    sorted
}

/// A field that chooses one of a list of types.
pub(in crate::pages::set) fn type_choice(
    label: &str,
    types: Vec<(&'static str, String)>,
    current: &str,
) -> Field {
    let (kinds, names): (Vec<&str>, Vec<String>) = types.into_iter().unzip();
    chosen(label, &kinds, &names, current)
}

pub(super) fn chosen(label: &str, choices: &[&str], names: &[String], current: &str) -> Field {
    Field::choice(named_choice(label, choices, names, current))
}

pub(super) fn named_choice<'a>(
    label: &'a str,
    choices: &[&str],
    names: &[String],
    current: &'a str,
) -> ChoiceField<'a> {
    let place = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    let shown = names.get(place).cloned().unwrap_or_default();
    ChoiceField {
        label,
        choices: choices.iter().map(|choice| choice.to_string()).collect(),
        names: Some(names.to_vec()),
        current,
        shown: Some(shown),
        ..ChoiceField::default()
    }
}

pub(super) fn names_in(table: &[(&str, &str)], choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| named_in(table, choice))
        .collect()
}

/// A percentage steps by fives.
pub(super) const PERCENT_STRIDES: Strides = (&[], 5);

pub(super) const TIME_STRIDES: Strides = (&[(20, 1), (100, 5), (500, 10), (2000, 50)], 100);

pub(super) const TENTH_SECONDS_STRIDES: Strides = (&[(20, 1), (50, 2), (100, 5), (300, 10)], 50);

pub(super) const HERTZ_STRIDES: Strides = (
    &[
        (100, 5),
        (500, 10),
        (1000, 25),
        (2000, 50),
        (5000, 100),
        (10000, 250),
    ],
    500,
);

pub(super) fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (
                fill::PART,
                named_in(labels::MSG_PART_NAMES, part).as_str().into(),
            ),
            (fill::SETTING, setting.into()),
        ],
    )
}

pub(super) fn rate_text(rate: i64) -> String {
    if rate == 0 {
        synths::MSG_RATE_OFF_SHOWN.to_string()
    } else {
        shown::hertz(rate)
    }
}

pub(super) fn arpeggio_field(value: &Data) -> Field {
    let steps: Vec<String> = value.as_list().map_or(Vec::new(), |steps| {
        steps
            .iter()
            .map(|step| step.as_i64().unwrap_or(0).to_string())
            .collect()
    });
    let shown = if steps.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        steps.join(synths::MSG_ARPEGGIO_SEPARATOR)
    };
    Field::opener(synths::MSG_ARPEGGIO_LABEL, &shown).with_clear(marks::MSG_NONE_SHOWN)
}

pub(super) fn part_list(sound: &Sound, part: &'static str) -> Option<PartList> {
    let described = crate::tables::sounds::described(&sound.part_type(part))?;
    let (key, items) = match described.layout {
        Layout::List(list) => (list.key, list.items),
        Layout::OneOfList(list) => (list.key, list.columns.first()?.items),
        Layout::InOrder | Layout::Items(_) | Layout::Columns(_) => return None,
    };
    let first = items.iter().find_map(|item| match item {
        LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(*setting),
        LayoutItem::Row(_) => None,
    })?;
    Some(PartList { part, key, first })
}
