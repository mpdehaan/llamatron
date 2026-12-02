// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When the generator starts again, each choice shown by its name.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{GENERATOR_RESTART, RESTARTS};
use llamatron_strings::labels;

use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{View, Written};
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::RestartView;

impl View for RestartView {
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = made.stored_value(GENERATOR_RESTART);
        let current = written.map_or(RESTARTS[0].to_string(), data_text);
        let mut choices = Vec::new();
        let mut names = Vec::new();
        for choice in RESTARTS {
            choices.push(choice.to_string());
            names.push(named_in(labels::MSG_RESTART_NAMES, choice));
        }
        let field = Field::choice(ChoiceField {
            label: labels::MSG_RESTART_LABEL,
            choices,
            current: &current,
            shown: Some(named_in(labels::MSG_RESTART_NAMES, &current)),
            ..ChoiceField::default()
        });
        vec![field.with_choice_labels(names)]
    }

    /// The first way of starting again leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_first = chosen == RESTARTS[0];
        Some((GENERATOR_RESTART, (!is_first).then(|| Data::text(chosen))))
    }
}
