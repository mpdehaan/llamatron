// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog an operation asks before it is applied, as data a front end shows: its title, the lines under it, what it
//! asks for and its buttons, each common dialog made by one constructor; and the answers it takes.

use std::ops::Range;

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_core::editing::typed::WholeRange;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, messages, named};

use crate::commands::bars::{Bar, CONFIRM_BUTTONS, DIALOG_BUTTONS, NOTICE_BUTTONS};
use crate::commands::pending_object::AnswerTitles;
use crate::fields::shown_numbers::typed_number;
use crate::objects::naming::NAME_LIMIT;

/// A dialog: its title, the lines under it, what it asks for, none for a question answered by its buttons alone, its
/// buttons, the titles of its answers where it has its own, and what it shows of a file where it is a question about
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialog {
    pub title: String,
    pub message: Vec<String>,
    pub inputs: Vec<DialogInput>,
    pub buttons: Bar,
    pub titles: Option<AnswerTitles>,
    pub file: Option<FileQuestion>,
}

/// What a question about a file shows besides its lines: the icon in its title, the file's name, which its lines say,
/// and the titles of its answers, with that of the answer that discards the set's changes where it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileQuestion {
    pub icon: Option<Icon>,
    pub name: String,
    pub titles: AnswerTitles,
    pub discard: Option<&'static str>,
}

/// What a dialog asks for: a choice among rows, a text typed in a box, or a setting of the operation's target asked
/// exactly as its field asks it, its box holding a first text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogInput {
    Choice(Choice),
    TextInput(TextInput),
    Field { setting: SettingId, first_text: String },
}

/// A choice among rows, each row carrying the answer choosing it gives, the title over them where they have one, the
/// cursor first on one, the row of the current choice, marked, where one is, and the tabs its rows stand in, none where
/// they stand in one list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub rows: Vec<ChoiceRow>,
    pub list_title: Option<String>,
    pub current: usize,
    pub chosen: Option<usize>,
    pub tabs: Vec<ChoiceTab>,
}

/// A tab of a choice: its title and the rows it shows, which follow the rows of the tab before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceTab {
    pub title: &'static str,
    pub rows: Range<usize>,
}

/// A text typed in a box, the box holding a first text, checked into an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextInput {
    pub first_text: String,
    pub check: Check,
}

/// A row of a choice: its cells as shown, the answer choosing it gives, the heading it stands under where the choice's
/// rows stand in groups, the text under the rows while the cursor is on it, where it has one, and whether it can be
/// taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRow {
    pub cells: Vec<String>,
    pub answer: Answer,
    pub heading: Option<&'static str>,
    pub footnote: Option<String>,
    pub is_available: bool,
}

impl ChoiceRow {
    /// A row under no heading that can be taken, with no text under the rows.
    pub fn new(cells: Vec<String>, answer: Answer) -> ChoiceRow {
        ChoiceRow { cells, answer, heading: None, footnote: None, is_available: true }
    }

    /// The row, standing under a heading where it has one.
    pub fn under(self, heading: Option<&'static str>) -> ChoiceRow {
        ChoiceRow { heading, ..self }
    }

    /// The row, with a text under the rows while the cursor is on it, where it has one.
    pub fn with_footnote(self, footnote: Option<String>) -> ChoiceRow {
        ChoiceRow { footnote, ..self }
    }

    /// The row, which can be taken or not.
    pub fn taken_where(self, is_available: bool) -> ChoiceRow {
        ChoiceRow { is_available, ..self }
    }
}

/// An answer to a dialog: a word of a fixed set, a name, a whole number, a text as typed, YES, the set's changes
/// discarded, or a field's choice by the key it stores, none for the choice that leaves the setting out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Word(&'static str),
    Name(String),
    Number(i64),
    Text(String),
    Yes,
    Discard,
    Choice(Option<String>),
}

/// What a typed text must be to answer a dialog: a whole number between bounds, a name of a thing the set holds, or
/// any text its field takes, the operation's change checking the name and the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Whole(WholeRange),
    Name,
    Text(TextLimit),
}

impl Check {
    /// The answer a typed text gives; refused, in the words of what it must be, where it is not one.
    pub fn answer(&self, text: &str) -> Result<Answer, Refused> {
        match self {
            Check::Whole(range) => range.whole(text).map(Answer::Number),
            Check::Name | Check::Text(_) => Ok(Answer::Text(text.to_string())),
        }
    }

    /// What the text typed may hold: a name's, its field's, or one line's.
    pub fn text_limit(&self) -> TextLimit {
        match self {
            Check::Name => NAME_LIMIT,
            Check::Text(limit) => *limit,
            Check::Whole(_) => TextLimit::ONE_LINE,
        }
    }
}

impl Dialog {
    /// A dialog of a title, lines, inputs and buttons.
    fn new(title: String, message: Vec<String>, inputs: Vec<DialogInput>, buttons: Bar) -> Dialog {
        Dialog { title, message, inputs, buttons, titles: None, file: None }
    }

    /// A question under a title, with lines under it, answered YES or NO.
    pub fn yes_no(title: String, message: Vec<String>) -> Dialog {
        Dialog::new(title, message, Vec::new(), CONFIRM_BUTTONS)
    }

    /// The question whether to delete something under a title that says its kind, such as "Delete song": a line that
    /// asks it of the thing by its name, then a line for each thing the deletion does besides; answered Delete or
    /// Cancel.
    pub(crate) fn deletion(title: &str, what: &str, effects: Vec<String>) -> Dialog {
        let titles = AnswerTitles { accept: ActionTitle::DELETE, refuse: ActionTitle::CANCEL };
        let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.into())]);
        let lines = std::iter::once(question).chain(effects).collect();
        Dialog { titles: Some(titles), ..Dialog::yes_no(title.to_string(), lines) }
    }

    /// A question about a file under a title, its line a text filled with the file's name.
    pub(crate) fn about_file(title: &str, line: &str, file: FileQuestion, buttons: Bar) -> Dialog {
        let message = vec![named(line, &[(fill::NAME, file.name.as_str().into())])];
        let dialog = Dialog::new(title.to_string(), message, Vec::new(), buttons);
        Dialog { file: Some(file), ..dialog }
    }

    /// A notice under a title, a titled refusal included, its lines under it, asking nothing.
    pub fn notice(title: &str, message: Vec<String>) -> Dialog {
        Dialog::new(title.to_string(), message, Vec::new(), NOTICE_BUTTONS)
    }

    /// A choice among rows under a title, the cursor on the first, answered by choosing a row.
    pub fn choice(title: &str, rows: Vec<ChoiceRow>) -> Dialog {
        let choice = Choice { rows, list_title: None, current: 0, chosen: None, tabs: Vec::new() };
        Dialog::new(
            title.to_string(),
            Vec::new(),
            vec![DialogInput::Choice(choice)],
            DIALOG_BUTTONS,
        )
    }

    /// A choice among rows standing in tabs under a title, each tab by its title with its rows, the cursor on the
    /// first tab's first row, answered by choosing a row.
    pub fn choice_in_tabs(title: &str, tabs: Vec<(&'static str, Vec<ChoiceRow>)>) -> Dialog {
        let mut rows = Vec::new();
        let mut choice_tabs = Vec::new();
        for (tab_title, tab_rows) in tabs {
            let first = rows.len();
            rows.extend(tab_rows);
            choice_tabs.push(ChoiceTab { title: tab_title, rows: first..rows.len() });
        }
        let dialog = Dialog::choice(title, rows);
        dialog.with_choice(|choice| Choice { tabs: choice_tabs.clone(), ..choice })
    }

    /// The tabs the dialog's choice stands in, none where it asks no choice or its rows stand in one list.
    pub fn choice_tabs(&self) -> &[ChoiceTab] {
        match self.input() {
            Some(DialogInput::Choice(choice)) => &choice.tabs,
            _ => &[],
        }
    }

    /// A choice among words of a fixed set under a title, each row the word, choosing it giving the word.
    pub fn of_words(title: &str, words: impl IntoIterator<Item = &'static str>) -> Dialog {
        let rows = words
            .into_iter()
            .map(|word| ChoiceRow::new(vec![word.to_string()], Answer::Word(word)));
        Dialog::choice(title, rows.collect())
    }

    /// A text typed in a box under a title, the box holding a first text, checked into an answer.
    pub fn text_input(title: String, first_text: String, check: Check) -> Dialog {
        let input = DialogInput::TextInput(TextInput { first_text, check });
        Dialog::new(title, Vec::new(), vec![input], CONFIRM_BUTTONS)
    }

    /// A setting of the operation's target asked as its field asks it, as `of_field` titles it and fills its box.
    pub fn field(setting: SettingId, row: &ResolvedRow) -> Dialog {
        let (title, first_text) = field_prompt(row);
        let input = DialogInput::Field { setting, first_text };
        Dialog::new(title, Vec::new(), vec![input], CONFIRM_BUTTONS)
    }

    /// A page's field typed in its box: titled as its prompt, its value in the box.
    pub fn of_field(row: &ResolvedRow) -> Dialog {
        let (title, first_text) = field_prompt(row);
        Dialog::text_input(title, first_text, Check::Text(row.text_limit))
    }

    /// The dialog, its choice's rows under a title of their own, where they have one.
    pub fn with_list_title(self, title: Option<&str>) -> Dialog {
        let list_title = title.map(str::to_string);
        self.with_choice(|choice| Choice { list_title: list_title.clone(), ..choice })
    }

    /// The dialog, its choice's cursor first on a row, which is marked as the current one.
    pub fn with_current(self, at: usize) -> Dialog {
        self.with_choice(|choice| Choice { current: at, chosen: Some(at), ..choice })
    }

    /// The dialog, its choice's cursor first on a row, no row marked.
    pub fn with_cursor(self, at: usize) -> Dialog {
        self.with_choice(|choice| Choice { current: at, ..choice })
    }

    /// The dialog, its choice changed as given.
    fn with_choice(mut self, change: impl Fn(Choice) -> Choice) -> Dialog {
        self.inputs = self
            .inputs
            .into_iter()
            .map(|input| match input {
                DialogInput::Choice(choice) => DialogInput::Choice(change(choice)),
                other => other,
            })
            .collect();
        self
    }

    /// What the dialog asks for, none for a question answered by its buttons alone.
    pub fn input(&self) -> Option<&DialogInput> {
        self.inputs.first()
    }

    /// Whether an answer is the one the dialog opened on: the row its cursor was first on, or the first text of its box.
    pub fn is_opening_answer(&self, answer: &Answer) -> bool {
        match self.input() {
            Some(DialogInput::Choice(choice)) => {
                choice.rows.get(choice.current).is_some_and(|row| row.answer == *answer)
            }
            Some(DialogInput::TextInput(input)) => {
                input.check.answer(&input.first_text).as_ref() == Ok(answer)
            }
            Some(DialogInput::Field { .. }) | None => false,
        }
    }
}

/// The title and first text of the box a setting's field is typed in: its prompt, else its label, and the object's own
/// value, a number as its field shows it with no unit, or the text that plays where the object leaves a text out.
pub fn field_prompt(row: &ResolvedRow) -> (String, String) {
    let title = row.title.clone().unwrap_or_else(|| row.label_with_number(row.label));
    let text = match &row.own {
        PlainValue::Whole(held) => typed_number(row, *held),
        PlainValue::Nothing => match &row.default {
            Some(PlainValue::Text(text)) => text.clone(),
            _ => String::new(),
        },
        own => own.choice_text().unwrap_or_default(),
    };
    (title, text)
}
