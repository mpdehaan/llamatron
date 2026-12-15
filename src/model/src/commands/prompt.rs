// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A prompt an operation asks before it is applied, as data a front end shows, and the answers it takes.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;

/// A prompt: a choice among rows under a title, each row carrying the answer choosing it gives; or a text typed in a
/// box under a title, the box holding a first text, checked into an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prompt {
    Choose { title: &'static str, rows: Vec<ChoiceRow> },
    Type { title: &'static str, first_text: String, check: Check },
}

/// A row of a choice: its cells as shown, and the answer choosing it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRow {
    pub cells: Vec<String>,
    pub answer: Answer,
}

/// An answer to a prompt: a word of a fixed set, a name, or a whole number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Word(&'static str),
    Name(String),
    Number(i64),
}

/// What a typed text must be to answer a prompt: a whole number between bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Whole(WholeRange),
}

impl Check {
    /// The answer a typed text gives; refused, in the words of what it must be, where it is not one.
    pub fn answer(&self, text: &str) -> Result<Answer, Refused> {
        match self {
            Check::Whole(range) => range.whole(text, "").map(Answer::Number).map_err(Refused::said),
        }
    }
}
