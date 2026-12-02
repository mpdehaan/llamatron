// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The digits typed into a cell of a grid, where a second digit makes a number with the first and the whole number is
//! one undo step.

use crate::page_core::app::App;

/// Whether a digit goes on with the number being typed or starts a number of its own.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Digit {
    Extends,
    Begins,
}

/// The digits typed into the cursor's cell so far, and how many undo steps the set had made when their number began.
#[derive(Default)]
pub(crate) struct TypedDigits {
    text: String,
    steps_at_start: u64,
}

impl TypedDigits {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// End the number being typed, as moving the cursor does.
    pub(crate) fn clear(&mut self) {
        self.text.clear();
    }

    /// Keep the digits a key left, before the key's change is made. A digit that extends the number joins the
    /// number's undo step only where the number has made one: digits that changed nothing, as a digit the cell
    /// already held, made none, and joining then would join the edit before the number.
    pub(crate) fn keep(&mut self, app: &mut App, text: String, digit: Digit) {
        let steps_made = app.document.undo_step_count();
        if digit == Digit::Begins {
            self.steps_at_start = steps_made;
        } else if steps_made > self.steps_at_start {
            app.document.continue_edit();
        }
        self.text = text;
    }
}
