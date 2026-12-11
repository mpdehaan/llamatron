// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A mixer's choice of a type, and the label of a part's setting.

use llamatron_strings::synths;
use llamatron_synthesis::synth::text::MSG_PART_NAMES;

use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Field};
use crate::prelude::*;

/// A field that chooses one of a list of types.
pub(in crate::pages::set) fn type_choice(
    label: &str,
    types: Vec<(&'static str, String)>,
    current: &str,
) -> Field {
    let (kinds, names): (Vec<&str>, Vec<String>) = types.into_iter().unzip();
    let place = kinds.iter().position(|kind| *kind == current).unwrap_or(0);
    let shown = names.get(place).cloned().unwrap_or_default();
    Field::choice(ChoiceField {
        label,
        choices: kinds.iter().map(|kind| kind.to_string()).collect(),
        names: Some(names),
        current,
        shown: Some(shown),
        ..ChoiceField::default()
    })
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
