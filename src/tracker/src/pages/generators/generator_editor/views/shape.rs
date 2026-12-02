// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A shape's fields.

use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::view_edit::stored_in_home;
use crate::tables::generator_views::ShapeView;

impl View for ShapeView {
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let fields = made.shape_fields(self.shape);
        let Some(home) = made.home.clone() else {
            return fields;
        };
        fields
            .into_iter()
            .map(|field| stored_in_home(field, &home))
            .collect()
    }
}
