// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Instrument page reads a sound's values and shows them: the small readers, the choice among named values, a part's types and list, and how far a time and a frequency step.

use llamatron_backend::parts::{Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, legends, marks, named, shown, synths};

use crate::document::settings::named_in;
use crate::fields::controls::number::Strides;
use crate::fields::field::{ChoiceField, Field};
use crate::playback::instrument_sound::{PartList, Sound, ENVELOPE_PARTS};
use crate::tables::sounds::offered_types;

pub(super) fn flag_or_on(value: &Data) -> bool {
    !matches!(value, Data::Bool(false))
}

/// Whether the instrument slides into glided steps: on unless set off.
pub(super) fn glides_on(sound: &Sound) -> bool {
    !matches!(sound.value(spec::GLIDES), Data::Bool(false))
}

pub(super) fn text(value: &Data) -> String {
    value.as_str().unwrap_or("").to_string()
}

pub(super) fn flag(value: &Data) -> bool {
    value.is_true()
}

/// How a choice that is no name, such as (none), begins.
pub(super) const NOT_A_NAME: char = '(';

/// A part's types, each with its name, in the order its picker lists them: the filter's and the envelopes' by name, as a
/// picker's choices are, an entry that is no name, such as (none), first; another part's in its own order.
pub(super) fn listed_types(part: &str) -> Vec<(&'static str, String)> {
    let mut types: Vec<(&'static str, String)> = offered_types(part)
        .into_iter()
        .map(|(kind, name)| (kind, name.to_string()))
        .collect();
    if part == spec::FILTER || ENVELOPE_PARTS.contains(&part) {
        types.sort_by_key(|(_, name)| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
    }
    types
}

/// A choice among values, each shown by its name.
pub(super) fn chosen(label: &str, choices: &[&str], names: &[String], current: &str) -> Field {
    Field::choice(named_choice(label, choices, names, current))
}

/// What a choice among values is made of, each value shown by its name.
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
        leaves_out: None,
    }
}

pub(super) fn names_in(table: &[(&str, &str)], choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| named_in(table, choice))
        .collect()
}

/// How far [ and ] step a gauge of times in milliseconds, coarser as they grow.
pub(super) const TIME_STRIDES: Strides = (&[(20, 1), (100, 5), (500, 10), (2000, 50)], 100);

/// How far a frequency in hertz steps, coarser as it rises, so that a cutoff crosses its range in a few presses.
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

/// A part's Arpeggio: its steps in a row, or none, edited in their own editor.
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
    Field::custom(synths::MSG_ARPEGGIO_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(marks::MSG_NONE_SHOWN)
}

/// The list a part's type lays out as columns, where its type is laid out as one.
pub(super) fn part_list(sound: &Sound, part: &'static str) -> Option<PartList> {
    let described = crate::tables::sounds::described(&sound.part_type(part))?;
    let Layout::List(list) = described.layout else {
        return None;
    };
    let first = list.items.iter().find_map(|item| match item {
        LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(*setting),
        LayoutItem::Row(_) => None,
    })?;
    Some(PartList {
        part,
        key: list.key,
        first,
    })
}
