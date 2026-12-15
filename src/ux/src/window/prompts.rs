// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's side of an operation the session runs: the prompt it waits on shown by one builder, a picker for a
//! choice or a box for a text, and its result applied once, a refusal in the status, the cursor where the outcome
//! puts it, a notice in a dialog.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Operation, Request};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, Status};
use llamatron_model::commands::prompt::Prompt;
use llamatron_session::prompts::Reply;

use crate::subwindows::confirmation::{telling, UiConfirmation};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

impl UiWindow {
    /// Run an operation on a request: its prompt shown, or its result applied.
    pub(crate) fn run_operation(&mut self, operation: &'static Operation, request: Request) {
        let result = self.session.run(operation, request);
        self.go_on(result);
    }

    /// Answer the prompt shown: the next prompt shown, or the result applied.
    pub(crate) fn answer_prompt(&mut self, reply: Reply<'_>) {
        let result = self.session.answer(reply);
        self.go_on(result);
    }

    /// The operation's result applied where it has one, else the prompt it waits on shown.
    pub(crate) fn go_on(&mut self, result: Option<Result<Outcome, Refused>>) {
        match result {
            Some(result) => self.apply_result(result),
            None => self.show_prompt(),
        }
    }

    /// The prompt the session waits on: a choice in a picker over the glass, the cursor on its current row; a text in
    /// a dialog's box; a question in a dialog answered YES or NO.
    fn show_prompt(&mut self) {
        let Some(state) = self.session.prompt() else { return };
        let question = UiQuestion::Prompt(state.title());
        match state.prompt().clone() {
            Prompt::Choose { title, rows, current } => {
                let rows = rows.into_iter().map(|row| row.cells).collect();
                let subject = UiPickerSubject::Question(question);
                self.open_picker(UiPicker::asking(subject, &title, rows, current));
            }
            Prompt::Type { title, first_text, .. } => {
                let asked = UiConfirmation::of_question(question, &title, Vec::new());
                self.confirm(asked.with_text(first_text));
            }
            Prompt::Confirm { title, lines } => {
                self.confirm(UiConfirmation::of_question(question, &title, lines));
            }
        }
    }

    /// An operation's result, the session having made its undo step: a refusal said in the status, or in a dialog under
    /// its title where it has one; else the cursor where the outcome puts it, its line in the status and its notice in
    /// a dialog.
    fn apply_result(&mut self, result: Result<Outcome, Refused>) {
        let outcome = match result {
            Ok(outcome) => outcome,
            Err(Refused { title: Some(title), lines }) => {
                return self.open_subwindow(telling(title, &lines));
            }
            Err(refusal) => return self.refuse(refusal.lines.concat()),
        };
        let visit = self.trail.top_mut();
        match outcome.focus_after {
            Some(FocusAfter::Step(step)) => visit.pattern.go_to_step(step),
            Some(FocusAfter::Top) => visit.pattern.go_to_top(),
            Some(FocusAfter::Scene(scene)) => {
                visit.cursor = Some(UiCursorPlace::SceneHeader(scene));
            }
            Some(FocusAfter::Track(track)) => {
                visit.cursor = Some(UiCursorPlace::TrackHeader(track));
            }
            Some(FocusAfter::Song) => visit.cursor = Some(UiCursorPlace::Corner),
            None => {}
        }
        match outcome.status {
            Some(Status::Told(text)) => self.tell(text),
            Some(Status::Refusal(text)) => self.refuse(text),
            None => {}
        }
        if let Some(notice) = outcome.notice {
            self.open_subwindow(telling(notice.title, &notice.lines));
        }
    }
}
