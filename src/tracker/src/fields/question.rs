// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions that fields ask in dialogs, and what the answers do.

use llamatron_names::fill;
use llamatron_strings::{errors, marks, named};

use crate::dialogs::{
    typed_integer, Answer, ChoiceDialog, GridChoiceDialog, Pick, PickManyDialog, PromptDialog,
    SoundDialog, WhenChosen,
};
use crate::fields::field::Edit;
use crate::page_core::app::App;
use crate::widgets::panels::grid_picker::{GridChoices, GridPage};
use crate::widgets::panels::pick_many::PickList;

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Number {
        title: String,
        value: i64,
        lowest: Option<i64>,
        highest: Option<i64>,
    },
    /// The dialog opens on the index `opens_on`.
    Choice {
        title: String,
        picks: Vec<Pick<String>>,
        opens_on: usize,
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
        pages: Vec<GridPage>,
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
            picks.push(Pick { shown, value });
        }
        Question::Choice {
            title: title.to_string(),
            picks,
            opens_on: index.unwrap_or(0),
        }
    }

    pub(crate) fn ask(self, app: &mut App) -> PendingAnswer {
        match self {
            Question::Choice {
                title,
                picks,
                opens_on,
            } => {
                let dialog = ChoiceDialog::answering(&title, picks, opens_on);
                app.show_dialog(Box::new(dialog));
                PendingAnswer::Choice
            }
            Question::Grid {
                title,
                options,
                current,
                choices,
                pages,
                details,
            } => {
                let grid = GridChoices::new(options, pages, current);
                let when_chosen = WhenChosen::Answers(choices);
                let dialog = GridChoiceDialog::new(&title, grid, details, when_chosen);
                app.show_dialog(Box::new(dialog));
                PendingAnswer::Choice
            }
            Question::Sound {
                title,
                top,
                groups,
                current,
            } => {
                app.show_dialog(Box::new(SoundDialog::new(&title, top, groups, current)));
                PendingAnswer::Choice
            }
            Question::Number {
                title,
                value,
                lowest,
                highest,
            } => {
                app.show_dialog(Box::new(PromptDialog::new(&title, &value.to_string())));
                PendingAnswer::Number(lowest, highest)
            }
            Question::Text { title, value } => {
                app.show_dialog(Box::new(PromptDialog::new(&title, &value)));
                PendingAnswer::Text
            }
            Question::Many {
                title,
                options,
                names,
                picked,
            } => {
                let list = PickList {
                    options,
                    names,
                    picked,
                    cursor: 0,
                };
                app.show_dialog(Box::new(PickManyDialog::new(&title, list)));
                PendingAnswer::Many
            }
        }
    }
}

impl PendingAnswer {
    pub(crate) fn edit_from_answer(self, app: &mut App, answer: Answer) -> Option<Edit> {
        match (self, answer) {
            (PendingAnswer::Choice, Answer::Chosen(chosen)) => Some(Edit::Choice(chosen)),
            (PendingAnswer::Number(lowest, highest), Answer::Typed(text)) => {
                parse_number_answer(app, &text, lowest, highest)
            }
            (PendingAnswer::Text, Answer::Typed(text)) => Some(Edit::Text(text)),
            (PendingAnswer::Many, Answer::Picked(picked)) => Some(Edit::Picked(picked)),
            _ => None,
        }
    }
}

fn parse_number_answer(
    app: &mut App,
    text: &str,
    lowest: Option<i64>,
    highest: Option<i64>,
) -> Option<Edit> {
    let number = typed_integer(app, text)?;
    let below = lowest.is_some_and(|lowest| number < lowest);
    let above = highest.is_some_and(|highest| number > highest);
    if !below && !above {
        return Some(Edit::Number(number));
    }
    let words = [
        (fill::NUMBER, number.into()),
        (fill::LOW, bound_text(lowest).as_str().into()),
        (fill::HIGH, bound_text(highest).as_str().into()),
    ];
    app.refuse(&named(errors::ERR_OUT_OF_RANGE, &words));
    None
}

fn bound_text(bound: Option<i64>) -> String {
    match bound {
        Some(bound) => bound.to_string(),
        None => marks::MSG_NO_BOUND_SHOWN.to_string(),
    }
}
