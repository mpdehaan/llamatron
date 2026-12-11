// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a sound's values and writes them as text, and builds its choices.

use llamatron_core::data::Data;
use llamatron_strings::synths;
use llamatron_synthesis::synth::text::MSG_PART_NAMES;

use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Field};
use crate::prelude::*;

pub(super) fn text(value: &Data) -> String {
    value.as_str().unwrap_or("").to_string()
}

pub(super) fn flag(value: &Data) -> bool {
    value.is_true()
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
    let place = choices.iter().position(|choice| *choice == current).unwrap_or(0);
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
    choices.iter().map(|choice| named_in(table, choice)).collect()
}

pub(super) fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (fill::PART, named_in(MSG_PART_NAMES, part).as_str().into()),
            (fill::SETTING, setting.into()),
        ],
    )
}
