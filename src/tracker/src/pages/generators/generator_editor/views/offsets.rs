// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of an arpeggiator's offsets, which opens their editor.

use llamatron_model::objects::generators::arp::ArpSettings;
use llamatron_strings::marks;

use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::{add_missing_offsets, GeneratorFieldBuilder};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::OffsetsView;

fn offsets_text(offsets: &[Option<i64>]) -> String {
    let mut shown = Vec::new();
    for offset in offsets {
        let number = offset.map(|whole| whole.to_string());
        shown.push(number.unwrap_or(marks::MSG_NO_NUMBER_MARK.to_string()));
    }
    shown.join(marks::MSG_NUMBER_ROW_GAP)
}

impl View for OffsetsView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let offsets = builder.settings().offsets();
        let shown = offsets.map_or(marks::MSG_NONE_SHOWN.to_string(), |offsets| {
            offsets_text(&offsets)
        });
        let field = Field::opener(self.label, &shown);
        vec![field.with_clear(marks::MSG_NONE_SHOWN)]
    }

    fn clear(&self, app: &mut App, generator_ref: &GeneratorRef) -> bool {
        generator_ref.change(app, |settings| settings.set_offsets(None));
        true
    }

    fn editor(
        &self,
        app: &mut App,
        _kind: &'static str,
        generator_ref: GeneratorRef,
    ) -> Option<Box<dyn Page>> {
        add_missing_offsets(app, &generator_ref);
        Some(Box::new(OneRowEditor::new(OffsetsEditor { generator_ref })))
    }
}
