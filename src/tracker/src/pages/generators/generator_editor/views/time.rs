// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that chooses a length of time.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::editors::time_field;
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::prelude::*;
use crate::tables::generator_views::{label_of, TimeView};

impl View for TimeView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let first = self.first.unwrap_or(marks::MSG_PATTERN_STEP_SHOWN);
        let written = builder.own_value(self.setting);
        vec![time_field(label_of(self.setting), written, first)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_first = Some(chosen.as_str()) == self.first;
        Some((self.setting, (!is_first).then(|| Data::text(chosen))))
    }
}
