// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs, with the answers that they give and the choices that they show.

pub mod about;
mod choice;
pub mod chord;
mod confirm;
mod export;
mod grid_choice;
pub mod grouped_choice;
mod help;
pub mod import;
#[cfg(test)]
mod import_tests;
pub mod imported;
pub mod keyswitch;
pub mod keyswitch_map;
mod message;
pub mod new_pattern;
#[cfg(test)]
mod new_pattern_tests;
mod pick_many;
mod prompt;
mod quit;
pub mod rename;
mod sound;

pub(crate) use choice::OnChoice;
pub use choice::PickerDialog;
pub use confirm::{ConfirmDialog, DefaultAnswer};
pub use export::ExportDialog;
pub use grid_choice::{grouped_grid, GridPickerDialog};
pub use help::HelpDialog;
pub use message::MessageDialog;
pub use pick_many::MultiPickerDialog;
pub use prompt::PromptDialog;
pub(crate) use prompt::{typed_integer, typed_length, IntegerRange};
pub use quit::{QuitAnswer, QuitDialog};
pub use sound::{Sound, SoundDialog};

use crate::prelude::*;
use crate::screen::drawing::wrapped;
use crate::widgets::controls::button::ButtonRow;

const TITLE_GAP: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum DialogAnswer {
    Chosen(String),
    Typed(String),
    Picked(Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PickerOption<T> {
    pub shown: String,
    pub value: T,
}

impl<T> PickerOption<T> {
    pub fn of(shown: &str, value: T) -> PickerOption<T> {
        PickerOption { shown: shown.to_string(), value }
    }
}

impl PickerOption<String> {
    pub fn name(name: &str) -> PickerOption<String> {
        PickerOption::of(name, name.to_string())
    }

    pub fn names(names: &[String]) -> Vec<PickerOption<String>> {
        names.iter().map(|name| PickerOption::name(name)).collect()
    }
}

fn message_lines(messages: &[String], buttons: &ButtonRow, width: usize) -> Vec<Text> {
    let mut lines: Vec<Text> =
        messages.iter().flat_map(|message| wrapped(message, width)).collect();
    lines.push(Text::default());
    lines.extend(buttons.boxed_lines());
    lines
}
