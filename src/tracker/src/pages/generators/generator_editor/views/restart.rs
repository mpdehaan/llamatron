// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that chooses when a generator restarts.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_names::file_format::RESTARTS;
use llamatron_strings::labels;

use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::RestartView;

impl View for RestartView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = builder.own_value(GeneratorField::Restart);
        let current = written.map_or(RESTARTS[0].to_string(), |value| data_text(&value));
        let mut choices = Vec::new();
        let mut names = Vec::new();
        for choice in RESTARTS {
            choices.push(choice.to_string());
            names.push(named_in(labels::MSG_RESTART_NAMES, choice));
        }
        let field = Field::choice(ChoiceField {
            label: labels::MSG_RESTART_LABEL,
            choices,
            names: Some(names),
            current: &current,
            shown: Some(named_in(labels::MSG_RESTART_NAMES, &current)),
            ..ChoiceField::default()
        });
        vec![field]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_first = chosen == RESTARTS[0];
        Some((
            GeneratorField::Restart,
            (!is_first).then(|| Data::text(chosen)),
        ))
    }
}
