// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A prompt an operation asks before it is applied, as data a front end shows, and the answers it takes.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;

/// A prompt: a choice among rows under a title, each row carrying the answer choosing it gives, the cursor first on
/// one; a text typed in a box under a title, the box holding a first text, checked into an answer; or a question under
/// a title, with lines under it, answered YES or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prompt {
    Choose { title: String, rows: Vec<ChoiceRow>, current: usize },
    Type { title: String, first_text: String, check: Check },
    Confirm { title: String, lines: Vec<String> },
}

/// A row of a choice: its cells as shown, and the answer choosing it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRow {
    pub cells: Vec<String>,
    pub answer: Answer,
}

/// An answer to a prompt: a word of a fixed set, a name, a whole number, a text as typed, or YES.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Word(&'static str),
    Name(String),
    Number(i64),
    Text(String),
    Yes,
}

/// What a typed text must be to answer a prompt: a whole number between bounds, or any text, which the operation's
/// change checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Whole(WholeRange),
    Text,
}

impl Check {
    /// The answer a typed text gives; refused, in the words of what it must be, where it is not one.
    pub fn answer(&self, text: &str) -> Result<Answer, Refused> {
        match self {
            Check::Whole(range) => range.whole(text, "").map(Answer::Number).map_err(Refused::said),
            Check::Text => Ok(Answer::Text(text.to_string())),
        }
    }
}

impl Prompt {
    /// A choice among rows under a title, the cursor on the first.
    pub fn choose(title: &str, rows: Vec<ChoiceRow>) -> Prompt {
        Prompt::Choose { title: title.to_string(), rows, current: 0 }
    }

    /// A question under a title, with no lines under it.
    pub fn confirm(title: String) -> Prompt {
        Prompt::Confirm { title, lines: Vec::new() }
    }
}
