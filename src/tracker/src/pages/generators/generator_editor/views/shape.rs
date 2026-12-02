// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A shape's fields.

use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::ShapeView;

impl View for ShapeView {
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let Some(generator_ref) = made.generator_ref.clone() else {
            return Vec::new();
        };
        made.shape_fields(self.shape, &generator_ref)
    }
}
