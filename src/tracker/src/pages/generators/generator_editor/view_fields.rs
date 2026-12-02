// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields several kinds of setting view share: a length of time, and whether the generator is on.

use llamatron_model::schema::tables::file_format::TIME_CHOICES;
use llamatron_strings::labels;

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::data_text;
use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Field};
use crate::pages::generators::view_edit::switch_enabled;

impl<'a> GeneratorFieldBuilder<'a> {
    /// A length of time chosen from the plain lengths, the first choice standing for none of its own.
    pub(super) fn time_field(&mut self, label: &str, setting: &str, first: &str) -> Field {
        let mut times: Vec<String> = TIME_CHOICES
            .iter()
            .filter(|time| **time != first)
            .map(|time| time.to_string())
            .collect();
        let current = self
            .stored_value(setting)
            .map_or(first.to_string(), data_text);
        if current != first && !times.contains(&current) {
            times.push(current.clone());
        }
        let mut choices = vec![first.to_string()];
        choices.extend(times);
        let name = |choice: &str| named_in(labels::MSG_TIME_NAMES, choice);
        let names: Vec<String> = choices.iter().map(|choice| name(choice)).collect();
        let mut field = Field::choice(ChoiceField {
            label,
            choices,
            current: &current,
            shown: Some(name(&current)),
            ..ChoiceField::default()
        })
        .with_clear(&name(first));
        field = field.with_choice_labels(names);
        field
    }

    /// Whether the generator is on, switched where its home is known.
    pub(super) fn enabled_field(&mut self) -> Field {
        let on = self.is_enabled();
        let field = Field::toggle(labels::MSG_ENABLED_LABEL, on);
        let Some(home) = self.home.clone() else {
            return field;
        };
        field.on_press(move |app| switch_enabled(app, &home, on))
    }
}
