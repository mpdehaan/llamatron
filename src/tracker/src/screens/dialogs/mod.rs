// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs: each asks one thing in a box laid over the page that opened it, and hands its answer back to that page,
//! or runs what it was given to do with it. Each dialog is a file of its own, drawn by the Dialog widget; this part
//! holds what they share: the answer, a message's lines, and the completion of a typed search.

mod choice;
mod confirm;
mod export;
mod grid_choice;
mod help;
mod message;
mod pick_many;
mod prompt;
mod quit;
mod sound;

pub use choice::ChoiceDialog;
pub use confirm::{ConfirmDialog, OpensOn};
pub use export::{ExportDialog, EXPORT_CHOICES};
pub use grid_choice::{grouped_grid, GridChoiceDialog, GridPage};
pub use help::HelpDialog;
pub use message::MessageDialog;
pub use pick_many::{PickManyDialog, PickedThen};
pub use prompt::PromptDialog;
pub(crate) use prompt::{typed_integer, typed_length};
pub use quit::{QuitDialog, QUIT_WITHOUT_SAVING, SAVE_THEN_QUIT};
pub use sound::{Sound, SoundDialog};

use crate::app::App;
use crate::text::{cell_width, Text};
use crate::widgets::button::ButtonRow;

/// The room a grid picker's choice takes beyond its text: a space either side and the gap after.
const CHOICE_ROOM: usize = 3;
/// The spaces either side of a choice.
const CHOICE_SPACES: usize = 2;
/// The gap between a grid picker's title and its page names.
const TITLE_GAP: usize = 2;
/// How many choices a choice dialog shows at once.
const SHOWN_CHOICES: usize = 12;

/// What a dialog answers: the place of the choice picked, or the text typed.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Chosen(usize),
    Typed(String),
}

/// What a dialog does with its answer: run something it was given, or hand the answer back to the page that opened it.
pub type Then = Box<dyn FnMut(&mut App, &Answer)>;

/// What a message or a question shows: each message wrapped to the width, a blank line, and its answers as boxed buttons,
/// each its name alone, the selected one double-lined.
fn message_lines(
    messages: &[String],
    buttons: &[&str],
    selected: usize,
    width: usize,
) -> Vec<Text> {
    let mut lines: Vec<Text> = messages
        .iter()
        .flat_map(|message| crate::drawing::wrapped(message, width))
        .collect();
    lines.push(Text::default());
    lines.extend(ButtonRow::named(buttons, Some(selected)).boxed_lines());
    lines
}

/// What was typed completed as far as every label found agrees, ignoring case.
pub(crate) fn completed_from(labels: &[String], typed: &str) -> String {
    let lowered = typed.to_lowercase();
    if labels.is_empty()
        || !labels
            .iter()
            .all(|label| label.to_lowercase().starts_with(&lowered))
    {
        return typed.to_string();
    }
    let first: Vec<char> = labels[0].chars().collect();
    let mut length = cell_width(typed);
    while length < first.len() {
        let longer: String = first[..length + 1]
            .iter()
            .collect::<String>()
            .to_lowercase();
        if !labels
            .iter()
            .all(|label| label.to_lowercase().starts_with(&longer))
        {
            break;
        }
        length += 1;
    }
    first[..length].iter().collect()
}
