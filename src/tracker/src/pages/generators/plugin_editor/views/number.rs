// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number within its setting's bounds.

use llamatron_model::file::data::Data;
use llamatron_model::schema::checking::plain_data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::NumberView;

impl View for NumberView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.number_field(self)
    }

    /// A number is left out where it is the default, or 0 where the view has none.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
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
