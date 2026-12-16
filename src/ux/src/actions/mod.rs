// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's commands: performing one, through the session's dispatcher, or the pattern page's own until its
//! commands' actions are the model's (C2); which bar shows which buttons (`bars`); the menu bar's tree (`menus`); and a
//! command's title, keys and hint as a button, a menu item and the keys list show them.

pub mod bars;
pub mod menus;
pub mod pattern;

#[cfg(test)]
mod tests;

use llamatron_model::commands::command::Command;
use llamatron_session::commands::dispatcher::CommandDispatcher;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_NOT_BUILT,
};

use crate::window::UiWindow;

/// What a pattern page's action does, given the key it was pressed with, none where it was chosen from the menu bar or
/// pressed as a button.
pub type UiActionDoing = fn(&mut UiWindow, Option<Key>);

/// What the window does for a pattern page's command, until the model declares it (C2); none where it is not built yet.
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

/// What the window does for a pattern page's command, where it does something.
fn pattern_doing(command: Command) -> Option<UiActionDoing> {
    pattern::ACTIONS.iter().find(|action| action.command == command).and_then(|action| action.does)
}

/// Whether a command does something.
pub fn is_built(command: Command) -> bool {
    command.is_built() || pattern_doing(command).is_some()
}

/// Do a command, pressed with a key or chosen without one.
pub fn perform(window: &mut UiWindow, command: Command, key: Option<Key>) {
    match pattern_doing(command) {
        Some(does) => does(window, key),
        None => CommandDispatcher::perform(window, command, key),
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
