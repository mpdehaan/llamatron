// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An on or off setting, its default the mode's where the view gives one by mode.

use llamatron_model::file::data::Data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::ToggleView;

impl ToggleView {
    /// Whether the setting is on where it is unwritten, in a mode of the generator: the mode's own default where the
    /// view gives one by mode.
    fn on_unwritten(&self, mode: Option<&str>) -> bool {
        let mut by_mode = self.by_mode.unwrap_or(&[]).iter();
        let found = by_mode.find(|(chosen, _)| Some(plain_text(chosen).as_str()) == mode);
        found.map_or(self.default, |(_, on)| *on)
    }
}

impl View for ToggleView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mode = made.mode();
        let unwritten = self.on_unwritten(mode.as_deref());
        let written = made.stored_value(self.setting);
        let on = written.map_or(unwritten, Data::is_true);
        vec![Field::toggle(self.label, on)]
    }

    /// On or off is left out where it is what the mode has unwritten.
    fn stored(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Toggle(on) = edit else {
            return None;
        };
        let is_unwritten = *on == self.on_unwritten(mode);
        Some((self.setting, (!is_unwritten).then_some(Data::Bool(*on))))
    }
}
