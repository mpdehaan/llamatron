// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a shape.

use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::TabledGeneratorRef;
use crate::tables::generator_views::ShapeView;

impl View for ShapeView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let Some(generator_ref) = builder.generator_ref.clone() else {
            return Vec::new();
        };
        builder.shape_fields(self.shape, &TabledGeneratorRef(generator_ref))
    }
}
