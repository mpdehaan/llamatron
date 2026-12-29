// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits run by the session as the model's operations, each one undo step: of the whole pattern by
//! keys, Size (S), Manipulate (M) and Load over (O), and the Size field's `[` and `]`, Size with the steps given; and
//! of a cell of its drawing.

use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{SIZE, STEPS_RANGE};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;

use crate::window::field_edit::UiFieldInput;
use crate::window::UiWindow;

impl UiWindow {
    /// The pattern the page shown edits, the cursor on its step; none on any other page.
    pub(crate) fn whole_pattern(&self) -> Option<WholePattern> {
        let visit = self.session.navigation.trail().top();
        let PageAddress::Item { mode: SidebarMode::Patterns, name } = &visit.address else {
            return None;
        };
        WholePattern::new(self.session.document.scope(), name, visit.pattern.step())
    }

    /// An operation of the whole pattern run by the session on the pattern shown.
    pub(crate) fn run_on_pattern(&mut self, operation: &'static Operation) {
        let Some(target) = self.whole_pattern() else { return };
        self.run_operation(operation, Request::new(Target::Pattern(target)));
    }

    /// An edit of a cell of a pattern's drawing run by the session as the model's operation; whether it changed the set.
    pub(crate) fn run_on_cell(&mut self, operation: &'static Operation, target: Target) -> bool {
        self.answer_on_cell(operation, Request::new(target))
    }

    /// An edit of a cell run with the answer given it, such as a number typed into a kit's lane; whether it changed the
    /// set.
    pub(crate) fn answer_on_cell(
        &mut self,
        operation: &'static Operation,
        request: Request,
    ) -> bool {
        let revision = self.session.document.revision();
        self.run_operation(operation, request);
        self.session.document.revision() != revision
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
}
