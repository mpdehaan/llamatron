// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number within its setting's bounds, shown as the view words it, and cleared to its default.

use llamatron_model::file::data::Data;
use llamatron_model::schema::validation::plain_data;
use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::fields::field::{Edit, Field, NumberField};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::NumberView;

impl NumberView {
    /// A number as the view words it: its word for 0 where it has one, or its template filled where it has one.
    fn worded(&self, number: i64) -> Option<String> {
        if number == 0 && self.zero_shown.is_some() {
            return self.zero_shown.map(str::to_string);
        }
        let template = self.shown?;
        Some(named(template, &[(fill::NUMBER, number.into())]))
    }

    /// The number the generator takes where the setting is unwritten, where the view has one.
    fn default_number(&self) -> Option<i64> {
        let text = plain_text(self.default.as_ref()?);
        text.parse::<i64>().ok()
    }
}

impl View for NumberView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    /// The number as written, or its default; where it has neither it shows (none) and starts at its lowest.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = made.stored_value(self.setting).and_then(Data::as_i64);
        let (lowest, highest) = made.limits_of(self.setting);
        let default = self.default_number();
        let none = marks::MSG_NONE_SHOWN.to_string();
        let number = written.or(default);
        let first = lowest.unwrap_or(0);
        let start = if written.is_none() {
            default.unwrap_or(first)
        } else {
            first
        };
        let shown = match number {
            Some(number) => self.worded(number),
            None => Some(none.clone()),
        };
        let cleared = match default {
            Some(default) => self.worded(default).unwrap_or(default.to_string()),
            None => none,
        };
        let field = Field::number(NumberField {
            label: self.label,
            number,
            lowest,
            highest,
            start,
            shown,
            ..NumberField::default()
        });
        vec![field.with_clear(&cleared)]
    }

    /// A number is left out where it is the default, or 0 where the view has none.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let value = Data::whole(*number);
        let is_unwritten = match &self.default {
            Some(default) => plain_data(default) == value,
            None => *number == 0,
        };
        Some((self.setting, (!is_unwritten).then_some(value)))
    }
}
