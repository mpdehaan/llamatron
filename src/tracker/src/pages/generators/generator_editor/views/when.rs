// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A view that is shown only if a condition is true.

use crate::fields::field::{Edit, Field};
use crate::pages::generators::generator_editor::views::{view_behavior, SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::WhenView;

impl View for WhenView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        if !builder.holds(self.when) {
            return Vec::new();
        }
        builder.fields_of(self.view)
    }

    fn has_own_field(&self) -> bool {
        false
    }

    fn written(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        view_behavior(self.view).written(edit, mode)
    }
}
