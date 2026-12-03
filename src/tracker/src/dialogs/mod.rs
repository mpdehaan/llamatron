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
pub mod imported;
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
pub(crate) use choice::WhenChosen;
pub use confirm::{ConfirmDialog, OpensOn};
pub use export::ExportDialog;
pub use grid_choice::{grouped_grid, GridChoiceDialog};
pub use help::HelpDialog;
pub use message::MessageDialog;
pub use pick_many::PickManyDialog;
pub use prompt::PromptDialog;
pub(crate) use prompt::{typed_integer, typed_length};
pub use quit::{QuitAnswer, QuitDialog};
pub use sound::{Sound, SoundDialog};

use crate::page_core::app::App;
use crate::screen::drawing::wrapped;
use crate::screen::text::Text;
use crate::widgets::controls::button::ButtonRow;

const TITLE_GAP: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Yes,
    Chosen(String),
    Typed(String),
    Picked(Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pick<T> {
    pub shown: String,
    pub value: T,
}

impl<T> Pick<T> {
    pub fn of(shown: &str, value: T) -> Pick<T> {
        Pick {
            shown: shown.to_string(),
            value,
        }
    }
}

impl Pick<String> {
    pub fn name(name: &str) -> Pick<String> {
        Pick::of(name, name.to_string())
    }

    pub fn names(names: &[String]) -> Vec<Pick<String>> {
        names.iter().map(|name| Pick::name(name)).collect()
    }
}

pub type Then = Box<dyn FnMut(&mut App, &Answer)>;

fn message_lines(messages: &[String], buttons: &ButtonRow, width: usize) -> Vec<Text> {
    let mut lines: Vec<Text> = messages
        .iter()
        .flat_map(|message| wrapped(message, width))
        .collect();
    lines.push(Text::default());
    lines.extend(buttons.boxed_lines());
    lines
}
