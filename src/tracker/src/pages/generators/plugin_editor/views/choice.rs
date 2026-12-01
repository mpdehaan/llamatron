// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice of a setting's values.

use llamatron_model::file::data::Data;
use llamatron_model::schema::checking::plain_data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::writing::plain_text;
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::ChoiceView;

impl View for ChoiceView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.choice_field(self)
    }

    /// A choice is written as the view's own value of it, and left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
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
