// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu bar, written as it stands (1119, 1128 A): llamatron (Quit); File (Open…, Save); Edit (Undo, Redo, then
//! Cut, Copy, Paste and Delete, the system's own items under llamatron's titles); the system's Window menu; Help (Help,
//! whose tabs hold the keys and About). Export's kinds of file, MIDI's four under them, are the top bar's Export
//! dialog's, in this tree's order. A display engine builds the system's menu bar from this tree, an item's title being
//! its action's and its shortcut its action's key with Command, and greys each item by its action's standing.

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
#[cfg(any(test, feature = "testing"))]
use llamatron_strings::text::labels::{PageName, MSG_MIDI_EXPORT_HEADING};
use llamatron_strings::text::window::{
    MSG_PROGRAM_NAME, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP,
    MSG_WINDOW_MENU_WINDOW,
};
use serde::{Deserialize, Serialize};

use crate::actions::title;
use crate::window::input::{UiChosenAction, UiUserInput};
use crate::window::UiWindow;

/// A menu: its title, whose items it holds, and its entries in order.
pub struct UiMenu {
    pub title: &'static str,
    pub kind: UiMenuKind,
    pub entries: &'static [UiMenuEntry],
}

/// Whose a menu is: llamatron's own, or one the system fills or adds to (its Window menu; the Help menu, where it
/// puts its search).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiMenuKind {
    Own,
    SystemWindow,
    SystemHelp,
}

/// An entry of a menu: an action's item, with the action's Command key as its shortcut; a menu that opens from it; or
/// one of the system's own items.
pub enum UiMenuEntry {
    Item(Command),
    Under(&'static UiMenu),
    System(UiSystemItem),
}

/// An item's shortcut: Command, with Shift or without, and a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiShortcut {
    pub is_shifted: bool,
    pub key: char,
}

impl UiShortcut {
    /// A command's shortcut: its key with Command; none where it has none.
    pub fn of(command: Command) -> Option<UiShortcut> {
        command_keys(command).keys.iter().find_map(|key| match *key {
            Key::Command(key) => Some(UiShortcut { is_shifted: false, key }),
            Key::ShiftCommand(key) => Some(UiShortcut { is_shifted: true, key }),
            _ => None,
        })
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

/// The Edit menu's items that are the system's own, each standing for llamatron's action of the same name: the system
/// acts on a text box's text, and the page passes it on anywhere else.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSystemItem {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl UiSystemItem {
    /// llamatron's action of the same name.
    pub fn action(self) -> Command {
        match self {
            UiSystemItem::Cut => Command::Cut,
            UiSystemItem::Copy => Command::Copy,
            UiSystemItem::Paste => Command::Paste,
            UiSystemItem::Delete => Command::Delete,
        }
    }
}

#[cfg(any(test, feature = "testing"))]
static MIDI_EXPORT: UiMenu = UiMenu {
    title: MSG_MIDI_EXPORT_HEADING,
    kind: UiMenuKind::Own,
    entries: &[
        UiMenuEntry::Item(Command::ExportStems),
        UiMenuEntry::Item(Command::ExportMultitrack),
        UiMenuEntry::Item(Command::ExportClips),
        UiMenuEntry::Item(Command::ExportGeneralMidi),
    ],
};

#[cfg(any(test, feature = "testing"))]
static EXPORT: UiMenu = UiMenu {
    title: PageName::EXPORT,
    kind: UiMenuKind::Own,
    entries: &[
        UiMenuEntry::Item(Command::ExportLiveSet),
        UiMenuEntry::Under(&MIDI_EXPORT),
        UiMenuEntry::Item(Command::ExportWav),
    ],
};

/// The menus on the bar, in its order.
pub static MENU_BAR: [UiMenu; 5] = [
    UiMenu {
        title: MSG_PROGRAM_NAME,
        kind: UiMenuKind::Own,
        entries: &[UiMenuEntry::Item(Command::Quit)],
    },
    UiMenu {
        title: MSG_WINDOW_MENU_FILE,
        kind: UiMenuKind::Own,
        entries: &[
            UiMenuEntry::Item(Command::NewSet),
            UiMenuEntry::Item(Command::Open),
            UiMenuEntry::Item(Command::Save),
        ],
    },
    UiMenu {
        title: MSG_WINDOW_MENU_EDIT,
        kind: UiMenuKind::Own,
        entries: &[
            UiMenuEntry::Item(Command::Undo),
            UiMenuEntry::Item(Command::Redo),
            UiMenuEntry::System(UiSystemItem::Cut),
            UiMenuEntry::System(UiSystemItem::Copy),
            UiMenuEntry::System(UiSystemItem::Paste),
            UiMenuEntry::System(UiSystemItem::Delete),
        ],
    },
    UiMenu { title: MSG_WINDOW_MENU_WINDOW, kind: UiMenuKind::SystemWindow, entries: &[] },
    UiMenu {
        title: MSG_WINDOW_MENU_HELP,
        kind: UiMenuKind::SystemHelp,
        entries: &[UiMenuEntry::Item(Command::KeysList)],
    },
];

impl UiMenu {
    /// The actions this menu and the menus under it list, the system's items by their actions.
    #[cfg(any(test, feature = "testing"))]
    pub fn actions(&self) -> Vec<Command> {
        let entries = self.entries.iter().flat_map(|entry| match entry {
            UiMenuEntry::Item(action) => vec![*action],
            UiMenuEntry::Under(under) => under.actions(),
            UiMenuEntry::System(item) => vec![item.action()],
        });
        entries.collect()
    }

    /// The system's items of this menu and of the menus under it, in order.
    pub fn system_items(&self) -> Vec<UiSystemItem> {
        let found = self.entries.iter().flat_map(|entry| match entry {
            UiMenuEntry::System(item) => vec![*item],
            UiMenuEntry::Under(under) => under.system_items(),
            UiMenuEntry::Item(..) => Vec::new(),
        });
        found.collect()
    }
}

/// The exports, in the Export menu's order, MIDI's under it included: what the top bar's Export drops down.
#[cfg(any(test, feature = "testing"))]
pub fn exports() -> Vec<Command> {
    EXPORT.actions()
}

/// The system's Edit items llamatron takes where no text box has the caret: those whose action applies here.
pub fn system_items_taken(window: &UiWindow) -> Vec<Command> {
    let items = MENU_BAR.iter().flat_map(UiMenu::system_items).map(UiSystemItem::action);
    let dispatcher = window.dispatcher();
    items.filter(|action| dispatcher.availability(*action) == Availability::Enabled).collect()
}
