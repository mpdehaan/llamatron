// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs, with the answers that they give and the choices that they show.

pub(crate) mod about;
mod choice;
pub(crate) mod chord;
mod confirm;
mod export;
mod grid_choice;
pub(crate) mod grouped_choice;
mod help;
pub(crate) mod import;
#[cfg(test)]
mod import_tests;
pub(crate) mod imported;
pub(crate) mod keyswitch;
pub(crate) mod keyswitch_map;
mod message;
pub mod new_pattern;
#[cfg(test)]
mod new_pattern_tests;
mod pick_many;
mod prompt;
mod quit;
pub(crate) mod rename;
mod sound;

pub(crate) use choice::{OnChoice, PickerDialog};
pub(crate) use confirm::{ConfirmDialog, DefaultAnswer};
pub(crate) use export::ExportDialog;
pub(crate) use grid_choice::{grouped_grid, GridPickerDialog};
pub(crate) use help::HelpDialog;
pub(crate) use message::MessageDialog;
pub(crate) use pick_many::MultiPickerDialog;
pub(crate) use prompt::{typed_length, IntegerRange, PromptDialog};
pub(crate) use quit::{QuitAnswer, QuitDialog};
pub(crate) use sound::SoundDialog;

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
pub(crate) struct PickerOption<T> {
    pub(crate) shown: String,
    pub(crate) value: T,
}

impl<T> PickerOption<T> {
    pub(crate) fn of(shown: &str, value: T) -> PickerOption<T> {
        PickerOption { shown: shown.to_string(), value }
    }
}

impl PickerOption<String> {
    pub(crate) fn name(name: &str) -> PickerOption<String> {
        PickerOption::of(name, name.to_string())
    }

    pub(crate) fn names(names: &[String]) -> Vec<PickerOption<String>> {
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
