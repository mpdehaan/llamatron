// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A prompt an operation asks before it is applied, as data a front end shows, and the answers it takes.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::typed::WholeRange;

/// A prompt: a choice among rows, a text typed in a box, a question answered YES or not at all, or a setting of the
/// operation's target asked exactly as its field asks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prompt {
    Choose(Choice),
    Type(TextBox),
    Confirm(Question),
    Field(SettingId),
}

/// A choice among rows under a title, each row carrying the answer choosing it gives, the cursor first on one, and the
/// row of the current choice, marked, where one is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub title: String,
    pub rows: Vec<ChoiceRow>,
    pub current: usize,
    pub chosen: Option<usize>,
}

/// A text typed in a box under a title, the box holding a first text, checked into an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBox {
    pub title: String,
    pub first_text: String,
    pub check: Check,
}

/// A question under a title, with lines under it, answered YES or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub lines: Vec<String>,
}

/// A row of a choice: its cells as shown, and the answer choosing it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRow {
    pub cells: Vec<String>,
    pub answer: Answer,
}

/// An answer to a prompt: a word of a fixed set, a name, a whole number, a text as typed, YES, or a field's choice by
/// the key it stores, none for the choice that leaves the setting out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Word(&'static str),
    Name(String),
    Number(i64),
    Text(String),
    Yes,
    Choice(Option<String>),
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
            Check::Whole(range) => range.whole(text, "").map(Answer::Number),
            Check::Text => Ok(Answer::Text(text.to_string())),
        }
    }
}

impl Choice {
    /// A choice among rows under a title, the cursor on the first.
    pub fn new(title: &str, rows: Vec<ChoiceRow>) -> Choice {
        Choice { title: title.to_string(), rows, current: 0, chosen: None }
    }

    /// The choice with a row marked as the current one, the cursor first on it.
    pub fn with_current(self, at: usize) -> Choice {
        Choice { current: at, chosen: Some(at), ..self }
    }

    /// A choice among words of a fixed set under a title, each row the word, choosing it giving the word.
    pub fn of_words(title: &str, words: impl IntoIterator<Item = &'static str>) -> Choice {
        let rows = words
            .into_iter()
            .map(|word| ChoiceRow { cells: vec![word.to_string()], answer: Answer::Word(word) });
        Choice::new(title, rows.collect())
    }
}

impl Question {
    /// A question under a title, with no lines under it.
    pub fn new(title: String) -> Question {
        Question { title, lines: Vec::new() }
    }
}
