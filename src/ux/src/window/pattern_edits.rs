// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of the whole pattern by keys, each through the session and one undo step: Size (S), Munge
//! (M), Reconfigure (R) and Load over (O), each the model's operation run by the session on the pattern shown; the Size
//! field's `[` and `]`, Size with the steps given; and a setting of a pattern changed as its field changes it.

use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::prompt::Answer;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::pattern::operations::{SIZE, STEPS_RANGE};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;

use crate::description::sidebar::UiModeId;
use crate::window::field_edit::{refusal_text, UiFieldInput};
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

impl UiWindow {
    /// The pattern the page shown edits, the cursor on its step; none on any other page.
    pub(crate) fn whole_pattern(&self) -> Option<WholePattern> {
        let visit = self.trail.top();
        let UiPageAddress::Item { mode: UiModeId::Patterns, name } = &visit.address else {
            return None;
        };
        WholePattern::new(self.session.document.scope(), name, visit.pattern.step())
    }

    /// An operation of the whole pattern run by the session on the pattern shown.
    pub(crate) fn run_on_pattern(&mut self, operation: &'static Operation) {
        let Some(target) = self.whole_pattern() else { return };
        self.run_operation(operation, Request::new(Target::Pattern(target)));
    }

    /// What a key does to the Size field on a pattern's Details: ENTER asks the steps as Size does, and `[` and `]` take
    /// a step away or add one, within the steps a pattern may have.
    pub(crate) fn edit_size(&mut self, input: UiFieldInput) {
        let Some(target) = self.whole_pattern() else { return };
        match input {
            UiFieldInput::Prompt => self.run_on_pattern(&SIZE),
            UiFieldInput::Step(by) => {
                let steps =
                    (target.steps as i64 + by).clamp(STEPS_RANGE.lowest, STEPS_RANGE.highest);
                let request = Request {
                    target: Target::Pattern(target),
                    answers: vec![Answer::Number(steps)],
                };
                self.run_operation(&SIZE, request);
            }
            UiFieldInput::Clear
            | UiFieldInput::Digit(_)
            | UiFieldInput::Flip
            | UiFieldInput::Drag(_) => {}
        }
    }

    /// One undo step of a pattern's edit, or its refusal in the status.
    pub(crate) fn finish_pattern_edit(&mut self, edit: Result<(), String>) {
        match edit {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Change a setting of a pattern as its field changes it, through the setting's row, as one undo step; refused in
    /// the setting's own words, nothing changed.
    pub(crate) fn edit_pattern_setting(
        &mut self,
        name: &str,
        setting: SettingId,
        edit: FieldEdit<'_>,
    ) {
        let rows = PatternRef { name: name.to_string() };
        let edited = self.session.document.change_set_in(|scope| rows.edit(scope, setting, edit));
        self.finish_pattern_edit(edited.map_err(|refusal| refusal_text(&refusal)));
    }
}
