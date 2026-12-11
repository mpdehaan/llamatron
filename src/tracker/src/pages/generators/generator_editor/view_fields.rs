// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds a field for a length of time, and a generator's Enabled field.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::TIME_CHOICES;
use llamatron_model::objects::choices::time_lengths::time_name;

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::data_text;
use crate::fields::field::{ChoiceField, Clearing, Field};

impl<'a> GeneratorFieldBuilder<'a> {
    /// A field that chooses a length from the plain lengths, showing the length written, else the first choice.
    pub(super) fn time_field(&mut self, label: &str, written: Option<Data>, first: &str) -> Field {
        let mut times: Vec<String> = TIME_CHOICES
            .iter()
            .filter(|time| **time != first)
            .map(|time| time.to_string())
            .collect();
        let current = written.map_or(first.to_string(), |value| data_text(&value));
        if current != first && !times.contains(&current) {
            times.push(current.clone());
        }
        let mut choices = vec![first.to_string()];
        choices.extend(times);
        let name = |choice: &str| time_name(choice).unwrap_or(choice).to_string();
        let names: Vec<String> = choices.iter().map(|choice| name(choice)).collect();
        Field::choice(ChoiceField {
            label,
            choices,
            names: Some(names),
            current: &current,
            shown: Some(name(&current)),
            ..ChoiceField::default()
        })
        .with_clear(Clearing::Reset)
    }
}
