// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord progression, edited in its own editor.

use crate::fields::field::Field;
use crate::pages::generators::chords_editor::ChordsEditor;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::Made;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::ProgressionView;
use crate::ui::app::App;
use crate::ui::page::Page;

impl View for ProgressionView {
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.progression_field(self.label)
    }

    /// The progression's editor. A progression is a named generator's alone: no track or clip builds one in.
    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        let GeneratorHome::Named { section, name } = home else {
            return None;
        };
        let editor = ChordsEditor {
            section,
            name,
            edited_row: 0,
        };
        Some(Box::new(OneRowEditor::new(editor)))
    }
}
