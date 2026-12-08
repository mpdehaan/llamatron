// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A toggle, whose default can depend on the generator's mode.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, ToggleView};

impl ToggleView {
    fn default_in_mode(&self, mode: Option<&str>) -> bool {
        self.by_mode
            .unwrap_or(&[])
            .iter()
            .find(|(chosen, _)| Some(plain_text(chosen).as_str()) == mode)
            .map_or(self.default, |(_, on)| *on)
    }
}

impl View for ToggleView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mode = builder.mode();
        let unwritten = self.default_in_mode(mode.as_deref());
        let written = builder.own_value(self.setting);
        let on = written.map_or(unwritten, |value| value.is_true());
        vec![Field::toggle(label_of(self.setting), on)]
    }

    fn stored(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Toggle(on) = edit else {
            return None;
        };
        let is_unwritten = *on == self.default_in_mode(mode);
        Some((self.setting, (!is_unwritten).then_some(Data::Bool(*on))))
    }
}
