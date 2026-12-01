// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drift's table of values, a row a value, which shows no field of its own.

use crate::fields::field::Field;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::DriftValuesView;

impl View for DriftValuesView {
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.drift_rows()
    }

    fn answers_its_field(&self) -> bool {
        false
    }
}
