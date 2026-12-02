// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A question a control asks in a dialog: a number or text to type, a choice to pick from a list, a grid or groups of
//! sounds, or several choices to pick together. A question opens its own dialog, and knows what the dialog's answer
//! makes of the control: the edit the control's change handler is given.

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

/// What a control asks in a dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    /// A number to type, between its bounds where it has them.
    Number {
        title: String,
        value: i64,
        lowest: Option<i64>,
        highest: Option<i64>,
    },
    /// A choice to pick from a list, each row what it shows and the value it gives, opening on a row.
    Choice {
        title: String,
        picks: Vec<Pick<String>>,
        opens_on: usize,
    },
    /// Text to type, over the text held now.
    Text { title: String, value: String },
    /// A choice to pick from a grid, on pages each named or not, with what each choice is said under it where details
    /// are given.
    Grid {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
        pages: Vec<GridPage>,
        details: Option<Vec<String>>,
    },
    /// A sound to pick from groups, each opening a flyout of its sounds, after rows of their own at the top; each sound a
    /// label and the value it answers with, current the value the dialog opens on.
    Sound {
        title: String,
        top: Vec<(String, usize)>,
        groups: Vec<(String, Vec<(String, usize)>)>,
        current: usize,
    },
    /// Several choices to pick together, each on or off: the values, the names they are shown by, and the values
    /// picked when it opens.
    Many {
        title: String,
        options: Vec<String>,
        names: Vec<String>,
        picked: Vec<String>,
    },
}

/// What a key makes of a control: an edit to apply, a question to ask first, whose answer is the edit, a new name to
/// ask for the control's owner, or the control's section opened or closed.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyOutcome {
    Edit(Edit),
    OpenDialog(Question),
    Rename,
    Section,
}

/// What the answer to a question asked means: one of its choices, a number between its bounds, its text, or several of
/// its choices.
pub(crate) enum PendingAnswer {
    Choice,
    Number(Option<i64>, Option<i64>),
    Text,
    Many,
}

impl Question {
    /// The picker of a choice: its title, the options shown, the values they give, and the current value, which the
    /// picker opens on, or the first where the value is none of them.
    pub(crate) fn choice_starting_at(
        title: &str,
        options: Vec<String>,
        choices: Vec<String>,
        current: &str,
    ) -> Question {
        let place = choices.iter().position(|choice| choice == current);
        let mut picks = Vec::new();
        for (shown, value) in options.into_iter().zip(choices) {
            picks.push(Pick { shown, value });
        }
        Question::Choice {
            title: title.to_string(),
            picks,
            opens_on: place.unwrap_or(0),
        }
    }

    /// Open the dialog that asks the question; what its answer will mean.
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
    /// The edit an answer to what was asked makes, or none where the answer does not fit it or a number typed is
    /// refused.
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

/// A number typed into a prompt, refused on the status line where it is no integer or falls outside the bounds given.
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

/// A prompt's bound as the refusal of a number out of range shows it.
fn bound_text(bound: Option<i64>) -> String {
    match bound {
        Some(bound) => bound.to_string(),
        None => marks::MSG_NO_BOUND_SHOWN.to_string(),
    }
}
