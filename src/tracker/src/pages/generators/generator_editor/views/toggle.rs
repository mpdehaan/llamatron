// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A toggle.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, ToggleView};

impl View for ToggleView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = builder.own_value(self.setting);
        let on = written.map_or(self.default, |value| value.is_true());
        vec![Field::toggle(label_of(self.setting), on)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Toggle(on) = edit else {
            return None;
        };
        let is_unwritten = *on == self.default;
        Some((self.setting, (!is_unwritten).then_some(Data::Bool(*on))))
    }
}
