// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu bar, written as it stands (1119, 1128 A): llamatron (Quit); File (New, Open…, Import MIDI, Save); Edit (Undo, Redo, then
//! Cut, Copy, Paste and Delete, the system's own items under llamatron's titles); the system's Window menu; Help (Help,
//! whose tabs hold the keys and About). Export's kinds of file are the top bar's Export dialog's, in the exporters'
//! table's order. A front end builds the system's menu bar from this tree, an item's title being its command's, and
//! greys each item by its command's availability.

use llamatron_strings::text::window::{
    MSG_PROGRAM_NAME, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP,
    MSG_WINDOW_MENU_WINDOW,
};

use crate::commands::command::Command;

/// A menu: its title, whose items it holds, and its entries in order.
pub struct Menu {
    pub title: &'static str,
    pub kind: MenuKind,
    pub entries: &'static [MenuEntry],
}

/// Whose a menu is: llamatron's own, or one the system fills or adds to (its Window menu; the Help menu, where it
/// puts its search).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKind {
    Own,
    SystemWindow,
    SystemHelp,
}

/// An entry of a menu: a command's item, or one of the system's own items.
pub enum MenuEntry {
    Item(Command),
    System(SystemMenuItem),
}

/// The Edit menu's items that are the system's own, each standing for llamatron's command of the same name: the system
/// acts on a text box's text, and the page passes it on anywhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize))]
pub enum SystemMenuItem {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl SystemMenuItem {
    /// llamatron's command of the same name.
    pub fn command(self) -> Command {
        match self {
            SystemMenuItem::Cut => Command::Cut,
            SystemMenuItem::Copy => Command::Copy,
            SystemMenuItem::Paste => Command::Paste,
            SystemMenuItem::Delete => Command::Delete,
        }
    }
}

/// The menus on the bar, in its order.
pub static MENU_BAR: [Menu; 5] = [
    Menu {
        title: MSG_PROGRAM_NAME,
        kind: MenuKind::Own,
        entries: &[MenuEntry::Item(Command::Quit)],
    },
    Menu {
        title: MSG_WINDOW_MENU_FILE,
        kind: MenuKind::Own,
        entries: &[
            MenuEntry::Item(Command::NewSet),
            MenuEntry::Item(Command::Open),
            MenuEntry::Item(Command::ImportMidi),
            MenuEntry::Item(Command::Save),
        ],
    },
    Menu {
        title: MSG_WINDOW_MENU_EDIT,
        kind: MenuKind::Own,
        entries: &[
            MenuEntry::Item(Command::Undo),
            MenuEntry::Item(Command::Redo),
            MenuEntry::System(SystemMenuItem::Cut),
            MenuEntry::System(SystemMenuItem::Copy),
            MenuEntry::System(SystemMenuItem::Paste),
            MenuEntry::System(SystemMenuItem::Delete),
        ],
    },
    Menu { title: MSG_WINDOW_MENU_WINDOW, kind: MenuKind::SystemWindow, entries: &[] },
    Menu {
        title: MSG_WINDOW_MENU_HELP,
        kind: MenuKind::SystemHelp,
        entries: &[MenuEntry::Item(Command::KeysList)],
    },
];

impl Menu {
    /// The commands this menu lists, the system's items by their commands.
    #[cfg(any(test, feature = "testing"))]
    pub fn commands(&self) -> Vec<Command> {
        let entries = self.entries.iter().map(|entry| match entry {
            MenuEntry::Item(command) => *command,
            MenuEntry::System(item) => item.command(),
        });
        entries.collect()
    }

    /// The system's items of this menu, in order.
    pub fn system_items(&self) -> Vec<SystemMenuItem> {
        let found = self.entries.iter().filter_map(|entry| match entry {
            MenuEntry::System(item) => Some(*item),
            MenuEntry::Item(..) => None,
        });
        found.collect()
    }
}
