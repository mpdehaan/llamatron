// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of steps, edited in its own editor.

use llamatron_strings::{legends, marks};

use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::step_row_editor::StepRowEditor;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::StepsView;

impl View for StepsView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, _made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let field = Field::custom(self.label, marks::MSG_CONFIGURE_STEPS);
        vec![field.with_enter(legends::What::EDIT)]
    }

    fn editor(
        &self,
        _app: &mut App,
        kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        let editor = StepRowEditor {
            kind,
            home,
            setting: self.setting,
            row_name: self.row_name,
            note: self.note,
        };
        Some(Box::new(OneRowEditor::new(editor)))
    }
}
