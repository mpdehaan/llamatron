// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window does for each of the model's commands, a file for each part of the window whose commands they are:
//! an action is declared once, by its command (whose text, scope and availability are the model's and whose keys are
//! the session's key table), with what it does. Which bar shows which buttons is `bars`, the menu bar's tree is
//! `menus`; what a key does, the button bars, the menu bar and the keys list all come from these.

pub mod arrange;
pub mod bars;
pub mod instrument;
pub mod lists;
pub mod menus;
pub mod modes;
pub mod pattern;
pub mod sections;
pub mod sidebar;
pub mod window;

#[cfg(test)]
mod tests;

use llamatron_model::commands::command::Command;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_NOT_BUILT,
};

use crate::window::UiWindow;

/// What an action does, given the key it was pressed with, none where it was chosen from the menu bar or pressed as
/// a button.
pub type UiActionDoing = fn(&mut UiWindow, Option<Key>);

/// What the window does for a command, asking the engine for what only the engine can do; none where it is not built
/// yet.
pub struct UiUserAction {
    pub command: Command,
    pub does: Option<UiActionDoing>,
}

impl UiUserAction {
    /// An action not built yet; `doing` says what it does.
    pub const fn new(command: Command) -> UiUserAction {
        UiUserAction { command, does: None }
    }

    /// The action, doing what `perform` does.
    pub const fn doing(self, perform: UiActionDoing) -> UiUserAction {
        UiUserAction { does: Some(perform), ..self }
    }
}

/// Every file's actions.
const TABLES: [&[UiUserAction]; 8] = [
    &window::ACTIONS,
    &arrange::ACTIONS,
    &instrument::ACTIONS,
    &pattern::ACTIONS,
    &sections::ACTIONS,
    &sidebar::ACTIONS,
    &modes::ACTIONS,
    &lists::ACTIONS,
];

/// The window's action for a command.
pub fn find(command: Command) -> Option<&'static UiUserAction> {
    TABLES.iter().flat_map(|table| table.iter()).find(|action| action.command == command)
}

/// Whether the window does something for a command.
pub fn is_built(command: Command) -> bool {
    find(command).is_some_and(|action| action.does.is_some())
}

/// Do a command's action, pressed with a key or chosen without one, asking the engine for what only it can do; where
/// it is not built yet, the status says so.
pub fn perform(window: &mut UiWindow, command: Command, key: Option<Key>) {
    match find(command).and_then(|action| action.does) {
        Some(does) => does(window, key),
        None => window.say_not_built(title(command)),
    }
}

/// The command's text.
pub fn title(command: Command) -> &'static str {
    command.definition().map_or("", |definition| definition.text)
}

/// The command's keys as a person reads them, a label shared by several keys (such as 1-6) once; none where it has no
/// key that shows.
pub fn shown_keys(command: Command) -> Option<String> {
    let keys = command_keys(command);
    if let Some(label) = keys.label {
        return Some(label.to_string());
    }
    let mut shown: Vec<String> = keys.keys.iter().filter_map(|key| key.shown()).collect();
    shown.dedup();
    (!shown.is_empty()).then(|| shown.join(MSG_WINDOW_KEYS_JOINED))
}

/// What the command's button says under the pointer: its title and its keys, and that it is not built yet where it is
/// not.
pub fn hint(command: Command) -> String {
    let hint = match shown_keys(command) {
        Some(keys) => named(
            MSG_WINDOW_ACTION_HINT,
            &[(fill::ACTION, title(command).into()), (fill::KEY, keys.as_str().into())],
        ),
        None => title(command).to_string(),
    };
    if is_built(command) {
        hint
    } else {
        named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, hint.as_str().into())])
    }
}
