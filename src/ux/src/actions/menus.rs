// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu bar, written as it stands (1119, 1128 A): llamatron (About, Quit); File (Open…, Save, Export with the
//! tracker's kinds of file, MIDI's four under it); Edit (Undo, Redo, then Cut, Copy, Paste and Delete, the system's own
//! items under llamatron's titles); the system's Window menu; Help (Keys). A display engine builds the
//! system's menu bar from this tree, an item's title being its action's, and greys each item by its action's standing.

use llamatron_strings::text::labels::{PageName, MSG_MIDI_EXPORT_HEADING};
use llamatron_strings::text::window::{
    MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP,
    MSG_WINDOW_MENU_WINDOW,
};
use serde::{Deserialize, Serialize};

use crate::actions::{standing, ActionId, ActionStanding};
use crate::keys::constants::{F3, O, Q, S, SLASH, Z};
use crate::window::UxWindow;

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

/// An entry of a menu: an action's item with its shortcut; a menu that opens from it; or one of the system's own items.
pub enum MenuEntry {
    Item(ActionId, Option<Shortcut>),
    Under(&'static Menu),
    System(SystemItem),
}

/// A shortcut: Command and a key, Shift and Command and a key, or a key alone, the key by the tracker's name for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Command(&'static str),
    ShiftCommand(&'static str),
    Alone(&'static str),
}

/// The Edit menu's items that are the system's own, each standing for llamatron's action of the same name: the system
/// acts on a text box's text, and the page passes it on anywhere else.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemItem {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl SystemItem {
    /// llamatron's action of the same name.
    pub fn action(self) -> ActionId {
        match self {
            SystemItem::Cut => ActionId::Cut,
            SystemItem::Copy => ActionId::Copy,
            SystemItem::Paste => ActionId::Paste,
            SystemItem::Delete => ActionId::Delete,
        }
    }
}

static MIDI_EXPORT: Menu = Menu {
    title: MSG_MIDI_EXPORT_HEADING,
    kind: MenuKind::Own,
    entries: &[
        MenuEntry::Item(ActionId::ExportStems, None),
        MenuEntry::Item(ActionId::ExportMultitrack, None),
        MenuEntry::Item(ActionId::ExportClips, None),
        MenuEntry::Item(ActionId::ExportGeneralMidi, None),
    ],
};

static EXPORT: Menu = Menu {
    title: PageName::EXPORT,
    kind: MenuKind::Own,
    entries: &[
        MenuEntry::Item(ActionId::ExportLiveSet, None),
        MenuEntry::Under(&MIDI_EXPORT),
        MenuEntry::Item(ActionId::ExportWav, None),
    ],
};

/// The menus on the bar, in its order.
pub static MENU_BAR: [Menu; 5] = [
    Menu {
        title: MSG_WINDOW_MENU_APP,
        kind: MenuKind::Own,
        entries: &[
            MenuEntry::Item(ActionId::About, Some(Shortcut::Alone(F3))),
            MenuEntry::Item(ActionId::Quit, Some(Shortcut::Command(Q))),
        ],
    },
    Menu {
        title: MSG_WINDOW_MENU_FILE,
        kind: MenuKind::Own,
        entries: &[
            MenuEntry::Item(ActionId::Open, Some(Shortcut::Command(O))),
            MenuEntry::Item(ActionId::Save, Some(Shortcut::Command(S))),
            MenuEntry::Under(&EXPORT),
        ],
    },
    Menu {
        title: MSG_WINDOW_MENU_EDIT,
        kind: MenuKind::Own,
        entries: &[
            MenuEntry::Item(ActionId::Undo, Some(Shortcut::Command(Z))),
            MenuEntry::Item(ActionId::Redo, Some(Shortcut::ShiftCommand(Z))),
            MenuEntry::System(SystemItem::Cut),
            MenuEntry::System(SystemItem::Copy),
            MenuEntry::System(SystemItem::Paste),
            MenuEntry::System(SystemItem::Delete),
        ],
    },
    Menu { title: MSG_WINDOW_MENU_WINDOW, kind: MenuKind::SystemWindow, entries: &[] },
    Menu {
        title: MSG_WINDOW_MENU_HELP,
        kind: MenuKind::SystemHelp,
        entries: &[MenuEntry::Item(ActionId::KeysList, Some(Shortcut::ShiftCommand(SLASH)))],
    },
];

impl Menu {
    /// The actions this menu and the menus under it list, the system's items by their actions.
    pub fn actions(&self) -> Vec<ActionId> {
        let entries = self.entries.iter().flat_map(|entry| match entry {
            MenuEntry::Item(action, _) => vec![*action],
            MenuEntry::Under(under) => under.actions(),
            MenuEntry::System(item) => vec![item.action()],
        });
        entries.collect()
    }

    /// The system's items of this menu and of the menus under it, in order.
    pub fn system_items(&self) -> Vec<SystemItem> {
        let found = self.entries.iter().flat_map(|entry| match entry {
            MenuEntry::System(item) => vec![*item],
            MenuEntry::Under(under) => under.system_items(),
            MenuEntry::Item(..) => Vec::new(),
        });
        found.collect()
    }
}

/// The exports, in the Export menu's order, MIDI's under it included: what the top bar's Export drops down.
pub fn exports() -> Vec<ActionId> {
    EXPORT.actions()
}

/// The system's Edit items llamatron takes where no text box has the caret: those whose action applies here.
pub fn system_items_taken(window: &UxWindow) -> Vec<ActionId> {
    let items = MENU_BAR.iter().flat_map(Menu::system_items).map(SystemItem::action);
    items.filter(|action| standing(window, *action) == ActionStanding::Applies).collect()
}
