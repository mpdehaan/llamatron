// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of a guitar's strums, shown as the ready-made bar it is, or as its own, and edited in its own editor.

use llamatron_names::fill;
use llamatron_strings::{labels, legends, marks, named};

use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::guitar_bar_editor::{GuitarBar, GuitarBarEditor};
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::GuitarBarView;

impl View for GuitarBarView {
    /// The bar by the name of the ready-made bar it is, or as its own, with its cells and their length.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let bar = GuitarBar::of(&|setting| made.stored_value(setting).cloned());
        let name = match bar.ready_name() {
            Some(ready) => named_in(labels::MSG_READY_BAR_NAMES, ready),
            None => labels::MSG_OWN_BAR.to_string(),
        };
        let words = [
            (fill::NAME, name.as_str().into()),
            (fill::COUNT, bar.strokes.len().into()),
            (fill::CELL, bar.cell.as_str().into()),
        ];
        let shown = named(marks::MSG_GUITAR_BAR_SHOWN, &words);
        vec![Field::custom(self.label, &shown).with_enter(legends::What::EDIT)]
    }

    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        Some(Box::new(OneRowEditor::new(GuitarBarEditor { home })))
    }
}
