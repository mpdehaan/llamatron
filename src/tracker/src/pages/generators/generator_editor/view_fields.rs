// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds a field for a length of time, and a generator's Enabled field.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{TimeLengthWords, TIME_CHOICES};

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::data_text;
use crate::fields::field::{ChoiceField, Clearing, Field};
use crate::pages::generators::view_edit::switch_enabled;
use crate::prelude::*;

/// The name a triplet or dotted length shows by; None for a length shown as written.
fn time_name(length: &str) -> Option<&'static str> {
    match length {
        TimeLengthWords::SIXTEENTH_TRIPLET => Some(labels::MSG_SIXTEENTH_TRIPLET_NAME),
        TimeLengthWords::DOTTED_SIXTEENTH => Some(labels::MSG_DOTTED_SIXTEENTH_NAME),
        TimeLengthWords::EIGHTH_TRIPLET => Some(labels::MSG_EIGHTH_TRIPLET_NAME),
        TimeLengthWords::DOTTED_EIGHTH => Some(labels::MSG_DOTTED_EIGHTH_NAME),
        TimeLengthWords::QUARTER_TRIPLET => Some(labels::MSG_QUARTER_TRIPLET_NAME),
        _ => None,
    }
}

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

    pub(super) fn enabled_field(&mut self) -> Field {
        let on = self.is_enabled();
        let field = Field::toggle(labels::MSG_ENABLED_LABEL, on);
        let Some(generator_ref) = self.generator_ref.clone() else {
            return field;
        };
        field.on_press(move |app| switch_enabled(app, &generator_ref, on))
    }
}
