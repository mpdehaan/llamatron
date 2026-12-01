// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of offsets, edited in its own editor.

use crate::fields::field::Field;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::offsets_editor::OffsetsEditor;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::{give_offsets, Made};
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::OffsetsView;
use crate::ui::app::App;
use crate::ui::page::Page;

impl View for OffsetsView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.offsets_field(self.setting, self.label)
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
