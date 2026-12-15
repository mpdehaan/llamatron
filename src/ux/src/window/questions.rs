// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions an edit asks before it is made, in a picker or a confirmation over the glass, and what each answer
//! goes on to do: the row chosen, or YES with the text typed in the box.

use llamatron_session::pattern_page::rows::edits::RowQuestion;
use llamatron_session::prompts::Reply;
use llamatron_strings::text::window::ActionTitle;

use crate::window::UiWindow;

/// A question an edit asks, with what it acts on: the prompt the session's operation waits on (by its command's title),
/// and a pattern's step's row's number, length or statement's part, its entry size and a kit's lane's number.
#[derive(Clone, Debug, PartialEq)]
pub enum UiQuestion {
    Prompt(&'static str),
    Row { at: UiStepRow, question: Box<RowQuestion> },
    EntrySize(String),
    LaneNumber(String),
}

/// A row of a pattern's step: the pattern by name, the step, counted from 0, and the row by its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiStepRow {
    pub name: String,
    pub step: usize,
    pub row: String,
}

impl UiQuestion {
    /// The title of the action that asks it.
    pub fn action(&self) -> &'static str {
        match self {
            UiQuestion::Prompt(title) => title,
            UiQuestion::Row { .. } => ActionTitle::OK,
            UiQuestion::EntrySize(_) => ActionTitle::ENTRY_SIZE,
            UiQuestion::LaneNumber(_) => ActionTitle::OK,
        }
    }
}

/// An answer: the row of a picker chosen, or YES with the text of its box, empty where it has none.
pub enum UiReply<'a> {
    Row(usize),
    Yes(&'a str),
}

impl UiWindow {
    /// Do what an answer to a question goes on to do; an answer a question does not take does nothing.
    pub(crate) fn reply(&mut self, question: UiQuestion, reply: &UiReply<'_>) {
        match (question, reply) {
            (UiQuestion::Prompt(_), UiReply::Row(row)) => self.answer_prompt(Reply::Row(*row)),
            (UiQuestion::Prompt(_), UiReply::Yes(text)) => self.answer_prompt(Reply::Yes(text)),
            (UiQuestion::Row { at, question }, reply) => self.answer_row(&at, &question, reply),
            (UiQuestion::EntrySize(name), UiReply::Row(row)) => self.choose_entry_size(&name, *row),
            (UiQuestion::LaneNumber(_), UiReply::Yes(text)) => self.type_lane_number(text),
            _ => {}
        }
    }
}
