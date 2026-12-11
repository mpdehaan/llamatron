// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions that fields ask in dialogs, and what the answers do.

use crate::dialogs::{
    typed_integer, DialogAnswer, GridPickerDialog, MultiPickerDialog, OnChoice, PickerDialog,
    PickerOption, PromptDialog, SoundDialog,
};
use crate::fields::field::Edit;
use crate::prelude::*;
use crate::widgets::panels::grid_picker::{GridPickerChoices, GridPickerPage};
use crate::widgets::panels::pick_many::MultiPickerList;

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Number {
        title: String,
        value: i64,
        lowest: Option<i64>,
        highest: Option<i64>,
    },
    /// The dialog opens on the index `opens_on`. The picks at the indexes `unavailable` are dim.
    Choice {
        title: String,
        picks: Vec<PickerOption<String>>,
        opens_on: usize,
        unavailable: Vec<usize>,
    },
    Text {
        title: String,
        value: String,
    },
    Grid {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
        pages: Vec<GridPickerPage>,
        details: Option<Vec<String>>,
    },
    /// Each group opens a flyout. `top` is listed before the groups. Sounds are labels with values,
    /// and `current` is the value that the dialog opens on.
    Sound {
        title: String,
        top: Vec<(String, usize)>,
        groups: Vec<(String, Vec<(String, usize)>)>,
        current: usize,
    },
    Many {
        title: String,
        options: Vec<String>,
        names: Vec<String>,
        picked: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyOutcome {
    Edit(Edit),
    OpenDialog(Question),
    Rename,
    Section,
    /// The cursor goes to the top of the column beside, as ENTER on a node of a tree goes into its panel.
    Across,
}

pub(crate) enum PendingAnswer {
    Choice,
    Number(Option<i64>, Option<i64>),
    Text,
    Many,
}

impl Question {
    pub(crate) fn choice_starting_at(
        title: &str,
        options: Vec<String>,
        choices: Vec<String>,
        current: &str,
    ) -> Question {
        let index = choices.iter().position(|choice| choice == current);
        let mut picks = Vec::new();
        for (shown, value) in options.into_iter().zip(choices) {
            picks.push(PickerOption { shown, value });
        }
        Question::Choice {
            title: title.to_string(),
            picks,
            opens_on: index.unwrap_or(0),
            unavailable: Vec::new(),
        }
    }

    /// The same choice with some of its values dim, which cannot be picked.
    pub(crate) fn without(mut self, values: &[String]) -> Question {
        if let Question::Choice { picks, unavailable, .. } = &mut self {
            let is_dim = |index: &usize| values.contains(&picks[*index].value);
            *unavailable = (0..picks.len()).filter(is_dim).collect();
        }
        self
    }

    pub(crate) fn ask(self, app: &mut App) -> PendingAnswer {
        match self {
            Question::Choice { title, picks, opens_on, unavailable } => {
                let mut dialog = PickerDialog::answering(&title, picks, opens_on);
                dialog.list.unavailable = unavailable;
                app.show_dialog(Box::new(dialog));
                PendingAnswer::Choice
            }
            Question::Grid { title, options, current, choices, pages, details } => {
                let grid = GridPickerChoices::new(options, pages, current);
                let when_chosen = OnChoice::Answers(choices);
                let dialog = GridPickerDialog::new(&title, grid, details, when_chosen);
                app.show_dialog(Box::new(dialog));
                PendingAnswer::Choice
            }
            Question::Sound { title, top, groups, current } => {
                app.show_dialog(Box::new(SoundDialog::new(&title, top, groups, current)));
                PendingAnswer::Choice
            }
            Question::Number { title, value, lowest, highest } => {
                app.show_dialog(Box::new(PromptDialog::new(&title, &value.to_string())));
                PendingAnswer::Number(lowest, highest)
            }
            Question::Text { title, value } => {
                app.show_dialog(Box::new(PromptDialog::new(&title, &value)));
                PendingAnswer::Text
            }
            Question::Many { title, options, names, picked } => {
                let list = MultiPickerList { options, names, picked, cursor: 0 };
                app.show_dialog(Box::new(MultiPickerDialog::new(&title, list)));
                PendingAnswer::Many
            }
        }
    }
}

impl PendingAnswer {
    pub(crate) fn edit_from_answer(self, app: &mut App, answer: DialogAnswer) -> Option<Edit> {
        match (self, answer) {
            (PendingAnswer::Choice, DialogAnswer::Chosen(chosen)) => Some(Edit::Choice(chosen)),
            (PendingAnswer::Number(lowest, highest), DialogAnswer::Typed(text)) => {
                parse_number_answer(app, &text, lowest, highest)
            }
            (PendingAnswer::Text, DialogAnswer::Typed(text)) => Some(Edit::Text(text)),
            (PendingAnswer::Many, DialogAnswer::Picked(picked)) => Some(Edit::Picked(picked)),
            _ => None,
        }
    }
}

/// A typed whole number, past a field's limits taking the nearest limit.
fn parse_number_answer(
    app: &mut App,
    text: &str,
    lowest: Option<i64>,
    highest: Option<i64>,
) -> Option<Edit> {
    let number = typed_integer(app, text)?;
    let number = lowest.map_or(number, |lowest| number.max(lowest));
    Some(Edit::Number(highest.map_or(number, |highest| number.min(highest))))
}
