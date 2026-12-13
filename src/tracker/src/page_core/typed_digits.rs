// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Digits typed into a cell. All the digits of a number are one undo step.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Digit {
    Extends,
    Begins,
}

#[derive(Default)]
pub(crate) struct TypedDigits {
    text: String,
    steps_at_start: u64,
}

impl TypedDigits {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn clear(&mut self) {
        self.text.clear();
    }

    /// Joins the number's undo step only if there is one. Otherwise the change would join an
    /// earlier edit.
    pub(crate) fn record_digit(&mut self, app: &mut App, text: String, digit: Digit) {
        let step_count = app.session.document.undo_step_count();
        if digit == Digit::Begins {
            self.steps_at_start = step_count;
        } else if step_count > self.steps_at_start {
            app.session.document.continue_edit();
        }
        self.text = text;
    }
}
