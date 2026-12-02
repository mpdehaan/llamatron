// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice of a setting's values, each shown by its name where the view names it.

use llamatron_model::file::data::Data;
use llamatron_model::schema::validation::plain_data;

use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::{data_text, plain_text};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::ChoiceView;

impl ChoiceView {
    /// A choice by the name the view gives it, or as it is written where the view names none of it.
    fn name_of(&self, choice: &str) -> String {
        let mut names = self.names.unwrap_or(&[]).iter();
        let found = names.find(|(named, _)| plain_text(named) == choice);
        found.map_or(choice.to_string(), |(_, name)| name.to_string())
    }
}

impl View for ChoiceView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = made.stored_value(self.setting);
        let current = written.map_or_else(|| plain_text(&self.default), data_text);
        let mut choices = Vec::new();
        let mut names = Vec::new();
        for choice in self.choices {
            let choice = plain_text(choice);
            names.push(self.name_of(&choice));
            choices.push(choice);
        }
        let named = ChoiceField {
            label: self.label,
            choices,
            current: &current,
            shown: self.names.map(|_| self.name_of(&current)),
            ..ChoiceField::default()
        };
        let field = Field::choice(named);
        if self.names.is_none() {
            return vec![field];
        }
        vec![field.with_choice_labels(names)]
    }

    /// A choice is written as the view's own value of it, and left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let mut choices = self.choices.iter();
        let found = choices.find(|choice| plain_text(choice) == *chosen);
        let value = found.map_or_else(|| Data::text(chosen), plain_data);
        let is_default = value == plain_data(&self.default);
        Some((self.setting, (!is_default).then_some(value)))
    }
}
