// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A view shown only when a condition holds, which acts as the view it shows.

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{acting, SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::WhenView;

impl View for WhenView {
    /// The fields of the view inside, each answering its own events, where the condition holds.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        if !made.holds(self.when) {
            return Vec::new();
        }
        made.fields_of(self.view)
    }

    fn answers_its_field(&self) -> bool {
        false
    }

    fn written(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        acting(self.view).written(edit, mode)
    }
}
