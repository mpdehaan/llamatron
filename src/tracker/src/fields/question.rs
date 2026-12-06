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
    /// A number that is shown and typed divided.
    Divided {
        title: String,
        value: i64,
        range: DividedRange,
    },
    /// The dialog opens on the index `opens_on`. The picks at the indexes `unavailable` are dim.
    Choice {
        title: String,
        picks: Vec<Pick<String>>,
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

/// The ends of a number before it is divided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DividedRange {
    pub lowest: i64,
    pub highest: i64,
    pub divisor: i64,
}

impl DividedRange {
    fn shown(&self, number: i64) -> String {
        (number as f64 / self.divisor as f64).to_string()
    }

    fn parse(&self, app: &mut App, text: &str) -> Option<Edit> {
        let typed = text.trim().parse::<f64>();
        let Some(typed) = typed.ok().filter(|typed| typed.is_finite()) else {
            let words = [(fill::TEXT, text.into())];
            app.refuse(&named(errors::ERR_TYPED_NOT_A_NUMBER, &words));
            return None;
        };
        let number = (typed * self.divisor as f64).round() as i64;
        if (self.lowest..=self.highest).contains(&number) {
            return Some(Edit::Number(number));
        }
        let words = [
            (fill::NUMBER, text.trim().into()),
            (fill::LOW, self.shown(self.lowest).as_str().into()),
            (fill::HIGH, self.shown(self.highest).as_str().into()),
        ];
        app.refuse(&named(errors::ERR_OUT_OF_RANGE, &words));
        None
    }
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
    Divided(DividedRange),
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
            unavailable: Vec::new(),
        }
    }

    /// The same choice with some of its values dim, which cannot be picked.
    pub(crate) fn without(mut self, values: &[String]) -> Question {
        if let Question::Choice {
            picks, unavailable, ..
        } = &mut self
        {
            let is_dim = |index: &usize| values.contains(&picks[*index].value);
            *unavailable = (0..picks.len()).filter(is_dim).collect();
        }
        self
    }

    pub(crate) fn ask(self, app: &mut App) -> PendingAnswer {
        match self {
            Question::Choice {
                title,
                picks,
                opens_on,
                unavailable,
            } => {
                let mut dialog = ChoiceDialog::answering(&title, picks, opens_on);
                dialog.list.unavailable = unavailable;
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
            Question::Divided {
                title,
                value,
                range,
            } => {
                app.show_dialog(Box::new(PromptDialog::new(&title, &range.shown(value))));
                PendingAnswer::Divided(range)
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
            (PendingAnswer::Divided(range), Answer::Typed(text)) => range.parse(app, &text),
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
