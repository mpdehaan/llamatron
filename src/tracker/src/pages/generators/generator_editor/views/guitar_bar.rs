// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of a guitar's bar of strokes, shown by the bar's name, which opens its editor, where its cells show.

use llamatron_strings::labels;

use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::guitar_bar_editor::{GuitarBar, GuitarBarEditor};
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::GuitarBarView;

impl View for GuitarBarView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let bar = GuitarBar::of(&|setting| builder.stored_value(setting).cloned());
        let name = match bar.ready_name() {
            Some(ready) => named_in(labels::MSG_READY_BAR_NAMES, ready),
            None => labels::MSG_OWN_BAR.to_string(),
        };
        vec![Field::opener(self.label, &name)]
    }

    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        generator_ref: GeneratorRef,
    ) -> Option<Box<dyn Page>> {
        Some(Box::new(OneRowEditor::new(GuitarBarEditor {
            generator_ref,
        })))
    }
}
