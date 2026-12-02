// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length of time chosen from the plain lengths.

use llamatron_model::file::data::Data;
use llamatron_strings::marks;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::TimeView;

impl View for TimeView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let first = self.first.unwrap_or(marks::MSG_PATTERN_STEP_SHOWN);
        vec![made.time_field(self.label, self.setting, first)]
    }

    /// The first choice the view names stands for no length of its own, and leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_first = Some(chosen.as_str()) == self.first;
        Some((self.setting, (!is_first).then(|| Data::text(chosen))))
    }
}
