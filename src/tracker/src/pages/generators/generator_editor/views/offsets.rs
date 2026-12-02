// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of offsets, each a number or a step left out, edited in its own editor.

use llamatron_model::file::data::Data;
use llamatron_strings::{legends, marks};

use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::{give_offsets, GeneratorFieldBuilder};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::OffsetsView;

/// A row of offsets as its field shows it: each offset's number, or the mark of a step left out.
fn offsets_text(offsets: &[Data]) -> String {
    let mut shown = Vec::new();
    for offset in offsets {
        let number = offset.as_whole().map(|whole| whole.to_string());
        shown.push(number.unwrap_or(marks::MSG_NO_NUMBER_MARK.to_string()));
    }
    shown.join(marks::MSG_NUMBER_ROW_GAP)
}

impl View for OffsetsView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let offsets = made.stored_value(self.setting).and_then(Data::as_list);
        let shown = offsets.map_or(marks::MSG_NONE_SHOWN.to_string(), offsets_text);
        let field = Field::custom(self.label, &shown).with_enter(legends::What::EDIT);
        vec![field.with_clear(marks::MSG_NONE_SHOWN)]
    }

    /// The offsets' editor, a generator with no offsets yet given a row of them first.
    fn editor(
        &self,
        app: &mut App,
        _kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        give_offsets(app, &home, self.setting);
        Some(Box::new(OneRowEditor::new(OffsetsEditor { home })))
    }
}
