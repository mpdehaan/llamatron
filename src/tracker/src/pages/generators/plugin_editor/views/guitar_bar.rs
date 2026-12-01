// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of a guitar's strums, edited in its own editor.

use llamatron_strings::legends;

use crate::fields::field::Field;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::guitar_bar_editor::GuitarBarEditor;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::Made;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::GuitarBarView;
use crate::ui::app::App;
use crate::ui::page::Page;

impl View for GuitarBarView {
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        let field = Field::custom(self.label, &made.bar_shown());
        vec![field.with_enter(legends::What::EDIT)]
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
