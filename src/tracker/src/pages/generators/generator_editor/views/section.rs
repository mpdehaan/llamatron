// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A heading with settings under it.

use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::{view_behavior, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::SectionView;

impl SectionView {
    fn is_set(&self, builder: &GeneratorFieldBuilder<'_>) -> bool {
        for inside in self.settings {
            let setting = view_behavior(inside).setting();
            if setting.is_some_and(|name| builder.stored_value(name).is_some()) {
                return true;
            }
        }
        false
    }
}

impl View for SectionView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mut fields = vec![Field::heading(self.heading, self.is_set(builder))];
        for inside in self.settings {
            fields.extend(builder.fields_of(inside));
        }
        fields
    }
}
