// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section of settings under a heading.

use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::{acting, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::SectionView;

impl SectionView {
    /// Whether a setting inside the section is written.
    fn is_set(&self, made: &GeneratorFieldBuilder<'_>) -> bool {
        for inside in self.settings {
            let setting = acting(inside).setting();
            if setting.is_some_and(|name| made.stored_value(name).is_some()) {
                return true;
            }
        }
        false
    }
}

impl View for SectionView {
    /// The section's heading, marked where a setting inside it is written, and its settings' fields.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mut fields = vec![Field::heading(self.heading, self.is_set(made))];
        for inside in self.settings {
            fields.extend(made.fields_of(inside));
        }
        fields
    }
}
