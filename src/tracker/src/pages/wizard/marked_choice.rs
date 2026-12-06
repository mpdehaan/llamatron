// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice of the song wizard's whose value comes from above until a person chooses: its first entry gives the field
//! back, marked with what it gives, such as `E (from subgenre)`.

use llamatron_strings::legends;

use super::names::from;
use crate::fields::field::{ChoiceField, Field};
use crate::fields::pickers::FROM_ABOVE;
use crate::widgets::controls::from_above::Above;

/// The field's label, the value from above and its name, the value a person chose, and every value with its name,
/// in their order. The value from above is left out of the rest unless a person chose it.
pub(super) struct MarkedChoice<'a> {
    pub(super) label: &'a str,
    pub(super) above: Above,
    pub(super) given: String,
    pub(super) given_name: String,
    pub(super) chosen: Option<String>,
    pub(super) values: Vec<(String, String)>,
}

fn clear_legend(above: Above) -> &'static str {
    match above {
        Above::Arc => legends::MSG_FROM_ARC_WHAT,
        Above::Energy => legends::MSG_FROM_ENERGY_WHAT,
        Above::Type => legends::MSG_FROM_TYPE_WHAT,
        Above::Pattern => legends::MSG_FROM_PATTERN_WHAT,
        Above::Instrument => legends::MSG_FROM_INSTRUMENT_WHAT,
        Above::Scene => legends::MSG_FROM_SCENE_WHAT,
        Above::Song => legends::MSG_FROM_SONG_WHAT,
        Above::Set | Above::Subgenre => legends::MSG_FROM_SUBGENRE_WHAT,
    }
}

impl MarkedChoice<'_> {
    pub(super) fn field(self) -> Field {
        let mut values = vec![FROM_ABOVE.to_string()];
        let mut names = vec![from(self.above, &self.given_name)];
        for (value, name) in self.values {
            if value == self.given && self.chosen.as_deref() != Some(&self.given) {
                continue;
            }
            values.push(value);
            names.push(name);
        }
        let shown = match &self.chosen {
            Some(chosen) => name_of(&values, &names, chosen),
            None => names[0].clone(),
        };
        let field = Field::choice(ChoiceField {
            label: self.label,
            choices: values,
            names: Some(names),
            current: self.chosen.as_deref().unwrap_or(FROM_ABOVE),
            shown: Some(shown),
            leaves_out: Some(FROM_ABOVE),
            ..ChoiceField::default()
        });
        match self.chosen {
            Some(_) => field.with_clear(clear_legend(self.above)),
            None => field,
        }
    }
}

/// The name a value is shown by, or the value itself.
fn name_of(values: &[String], names: &[String], value: &str) -> String {
    let place = values.iter().position(|each| each == value);
    place
        .and_then(|place| names.get(place))
        .map_or(value.to_string(), String::clone)
}
