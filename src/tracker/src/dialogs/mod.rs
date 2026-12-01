// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs: each asks one thing in a box laid over the page that opened it, and hands its answer back to that page,
//! or runs what it was given to do with it. Each dialog is a file of its own, drawn by the Dialog widget; this part
//! holds what they share: the answer, a message's lines, and the completion of a typed search.

pub mod about;
mod choice;
pub mod chord;
mod confirm;
mod export;
mod grid_choice;
pub mod grouped_choice;
mod help;
pub mod import;
pub mod keyswitch;
pub mod keyswitch_map;
mod message;
pub mod new_pattern;
mod pick_many;
mod prompt;
mod quit;
pub mod rename;
mod sound;

pub use choice::ChoiceDialog;
pub use confirm::{ConfirmDialog, OpensOn};
pub use export::{ExportDialog, EXPORT_CHOICES};
pub use grid_choice::{grouped_grid, GridChoiceDialog};
pub use help::HelpDialog;
pub use message::MessageDialog;
pub use pick_many::PickManyDialog;
pub use prompt::PromptDialog;
pub(crate) use prompt::{typed_integer, typed_length};
pub use quit::{QuitDialog, QUIT_WITHOUT_SAVING, SAVE_THEN_QUIT};
pub use sound::{Sound, SoundDialog};

use crate::ui::app::App;
use crate::ui::text::Text;
use crate::widgets::controls::button::ButtonRow;

/// The gap between a grid picker's title and its page names.
const TITLE_GAP: usize = 2;

/// What a dialog answers: the place of the choice picked, the text typed, or the values picked together.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Chosen(usize),
    Typed(String),
    Picked(Vec<String>),
}

/// What a dialog does with its answer: run something it was given, or hand the answer back to the page that opened it.
pub type Then = Box<dyn FnMut(&mut App, &Answer)>;

/// What a message or a question shows: each message wrapped to the width, a blank line, and its answers as boxed buttons,
/// each its name alone, the selected one double-lined.
fn message_lines(messages: &[String], buttons: &ButtonRow, width: usize) -> Vec<Text> {
    let mut lines: Vec<Text> = messages
        .iter()
        .flat_map(|message| crate::ui::drawing::wrapped(message, width))
        .collect();
    lines.push(Text::default());
    lines.extend(buttons.boxed_lines());
    lines
}
