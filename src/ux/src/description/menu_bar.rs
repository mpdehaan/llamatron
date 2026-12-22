// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's menu bar as the window describes the model's menus: each item's command, title and shortcut, and the
//! system's Edit items llamatron takes where the person is. The window program, which uses this crate alone, reaches
//! the model's menu tree through it.

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
pub use llamatron_model::commands::menus::{Menu, MenuEntry, MenuKind, SystemMenuItem, MENU_BAR};
use llamatron_session::commands::dispatcher::CommandDispatcher;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;

use crate::actions::title;
use crate::window::input::{UiChosenAction, UiUserInput};

/// An item's shortcut: Command, with Shift or without, and a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiShortcut {
    pub is_shifted: bool,
    pub key: char,
}

impl UiShortcut {
    /// A command's shortcut: its key with Command; none where it has none.
    pub fn of(command: Command) -> Option<UiShortcut> {
        command_keys(command).keys.iter().find_map(|key| UiShortcut::from_key(*key))
    }

    /// The shortcut a key pressed is; none for a key without Command.
    pub fn from_key(key: Key) -> Option<UiShortcut> {
        match key {
            Key::Command(key) => Some(UiShortcut { is_shifted: false, key }),
            Key::ShiftCommand(key) => Some(UiShortcut { is_shifted: true, key }),
            _ => None,
        }
    }
}

/// An item of the system's menu bar as the window describes it: the command it sends back when chosen, its title and
/// its shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiMenuItem {
    pub command: Command,
    pub title: &'static str,
    pub shortcut: Option<UiShortcut>,
}

impl UiMenuItem {
    /// A command's item.
    pub fn of(command: Command) -> UiMenuItem {
        let title = title(command);
        UiMenuItem { command, title, shortcut: UiShortcut::of(command) }
    }

    /// The input the item sends to the window when chosen.
    pub fn chosen(self) -> UiUserInput {
        UiUserInput::Action(UiChosenAction { action: self.command })
    }
}

/// The system's Edit items llamatron takes where no text box has the caret: those whose command is enabled here.
pub fn system_items_taken(dispatcher: &CommandDispatcher) -> Vec<Command> {
    let items = MENU_BAR.iter().flat_map(Menu::system_items).map(SystemMenuItem::command);
    items.filter(|command| dispatcher.availability(*command) == Availability::Enabled).collect()
}
