// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's question asked before its edit is made, as the model's prompt any front end shows and the answer
//! turned back into the edit: a row's number, length or statement's part, and a kit lane's number. They stay with the
//! page's edits until those move into the model.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::prompt::{Answer, Check, Choice, ChoiceRow, Prompt, TextBox};

use crate::pattern_page::rows::edits::{RowEdit, RowQuestion};
use crate::pattern_page::PatternPage;

/// A question of a pattern's page waiting on its prompt: a row of a step's, or the number in the lane under a kit's
/// cursor.
#[derive(Clone, Debug, PartialEq)]
pub enum PageQuestion {
    Row { at: StepRowPlace, question: RowQuestion },
    Lane,
}

/// Where a row of a pattern's step stands: the pattern by name, the step, counted from 0, and the row by its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRowPlace {
    pub name: String,
    pub step: usize,
    pub row: String,
}

/// A box asking a text under a title, a first text in it, the question's own answer checking it.
fn text_prompt(title: &str, first_text: String) -> Prompt {
    Prompt::Type(TextBox { title: title.to_string(), first_text, check: Check::Text })
}

/// A picker under a title, a row each choice as shown, answered by the choice's place, opening on the current one.
fn choice_prompt(title: &str, shown: Vec<String>, current: usize) -> Prompt {
    let rows = (0..)
        .zip(shown)
        .map(|(at, shown)| ChoiceRow { cells: vec![shown], answer: Answer::Number(at) });
    Prompt::Choose(Choice { current, ..Choice::new(title, rows.collect()) })
}

impl RowQuestion {
    /// The prompt the question asks: a number or a length in a box holding its value, a row's choice in a picker, a
    /// statement's part in a picker or in a box; none for a chord, which the Chord dialog asks.
    pub fn prompt(&self) -> Option<Prompt> {
        match self {
            RowQuestion::Number(asked) => Some(text_prompt(&asked.title, asked.value.to_string())),
            RowQuestion::Length { title, value, .. } => Some(text_prompt(title, value.clone())),
            RowQuestion::Choice(asked) => {
                Some(choice_prompt(&asked.title, asked.shown.clone(), asked.current))
            }
            RowQuestion::Statement(statement) if statement.choices.is_some() => {
                Some(choice_prompt(
                    &statement.title,
                    statement.shown_choices(),
                    statement.current_place(),
                ))
            }
            RowQuestion::Statement(statement) => {
                Some(text_prompt(&statement.title, statement.current_text()))
            }
            RowQuestion::Chord { .. } => None,
        }
    }

    /// The edit an answer to its prompt makes: the row's value or the statement's part chosen by its place, or the
    /// text typed; refused
    /// where the text is no such number or length, or lies outside its bounds.
    pub fn answered(&self, answer: &Answer) -> Result<RowEdit, Refused> {
        match (self, answer) {
            (RowQuestion::Statement(statement), Answer::Number(at)) => {
                Ok(statement.chosen(usize::try_from(*at).unwrap_or_default()))
            }
            (RowQuestion::Choice(asked), Answer::Number(at)) => {
                Ok(asked.chosen(usize::try_from(*at).unwrap_or_default()))
            }
            (_, Answer::Text(text)) => self.answer(text),
            _ => Ok(RowEdit::default()),
        }
    }
}

impl PatternPage<'_> {
    /// The number in the lane under a kit's cursor asked in a box holding it, titled as the lane; none off a hit.
    pub fn lane_prompt(&self) -> Option<Prompt> {
        let hit = self.hit()?;
        let lane = self.view.kit().stepped_lane();
        Some(text_prompt(lane.title(), lane.number(hit).to_string()))
    }
}
