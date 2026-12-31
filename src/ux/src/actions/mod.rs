// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's commands: performing one, through the session's dispatcher, or the pattern page's own until its
//! commands' actions are the model's (C2); and a command's title, keys and hint as a button, a menu item and the keys
//! list show them.

pub mod pattern;

#[cfg(test)]
mod tests;

use llamatron_model::commands::command::Command;
use llamatron_session::commands::dispatcher::CommandDispatcher;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::names::MSG_NUMBER_JOINT;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_NOT_BUILT,
};

use crate::window::UiWindow;

/// What a pattern page's action does.
pub type UiActionDoing = fn(&mut UiWindow);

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
        Some(does) => does(window),
        None => CommandDispatcher::perform(window, command, key),
    }
}

pub fn perform_second_click(window: &mut UiWindow, command: Command, key: Option<Key>) {
    match pattern_doing(command).filter(|_| command.second_click_action().is_some()) {
        Some(does) => does(window),
        None => CommandDispatcher::perform_second_click(window, command, key),
    }
}

/// The command's text.
pub fn title(command: Command) -> &'static str {
    command.definition().map_or("", |definition| definition.text)
}

/// A command's keys as a person reads them, signs that follow each other as one word ("[]") and digits as the first and
/// the last ("1-9"); none where it has no key that shows.
pub fn shown_keys(keys: &[Key]) -> Option<String> {
    let mut keys = keys.to_vec();
    keys.retain(|key| key.shown().is_some());
    keys.dedup_by_key(|key| key.shown());
    let words = keys
        .chunk_by(|key, next| key.is_sign() && next.is_sign() || key.is_digit() && next.is_digit());
    let words: Vec<String> = words.map(shown_word).collect();
    (!words.is_empty()).then(|| words.join(MSG_WINDOW_KEYS_JOINED))
}

fn shown_word(keys: &[Key]) -> String {
    let joined = |keys: &[Key], joint: &str| {
        keys.iter().filter_map(|key| key.shown()).collect::<Vec<_>>().join(joint)
    };
    match keys {
        [first, .., last] if first.is_digit() => joined(&[*first, *last], MSG_NUMBER_JOINT),
        keys => joined(keys, ""),
    }
}

/// What the command's button says under the pointer: its title and its keys, and that it is not built yet where it is
/// not.
pub fn hint(command: Command) -> String {
    hint_with_keys(command, command_keys(command))
}

/// What the command's button says under the pointer with the keys given.
pub fn hint_with_keys(command: Command, keys: &[Key]) -> String {
    let hint = match shown_keys(keys) {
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
