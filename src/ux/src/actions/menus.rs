// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu bar, written as it stands (1119, 1128 A): llamatron (Quit); File (Open…, Save); Edit (Undo, Redo, then
//! Cut, Copy, Paste and Delete, the system's own items under llamatron's titles); the system's Window menu; Help (Help,
//! whose tabs hold the keys and About). Export's kinds of file, MIDI's four under them, are the top bar's Export
//! dialog's, in this tree's order. A display engine builds the
//! system's menu bar from this tree, an item's title being its action's, and greys each item by its action's standing.

use llamatron_strings::text::labels::{PageName, MSG_MIDI_EXPORT_HEADING};
use llamatron_strings::text::window::{
    MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP,
    MSG_WINDOW_MENU_WINDOW,
};
use serde::{Deserialize, Serialize};

use crate::actions::{standing, UiActionId, UiActionStanding};
use crate::keys::constants::{N, O, Q, S, SLASH, Z};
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

/// An entry of a menu: an action's item with its shortcut; a menu that opens from it; or one of the system's own items.
pub enum UiMenuEntry {
    Item(UiActionId, Option<UiShortcut>),
    Under(&'static UiMenu),
    System(UiSystemItem),
}

/// A shortcut: Command and a key, Shift and Command and a key, or a key alone, the key by the tracker's name for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiShortcut {
    Command(&'static str),
    ShiftCommand(&'static str),
    Alone(&'static str),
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
    pub fn action(self) -> UiActionId {
        match self {
            UiSystemItem::Cut => UiActionId::Cut,
            UiSystemItem::Copy => UiActionId::Copy,
            UiSystemItem::Paste => UiActionId::Paste,
            UiSystemItem::Delete => UiActionId::Delete,
        }
    }
}

static MIDI_EXPORT: UiMenu = UiMenu {
    title: MSG_MIDI_EXPORT_HEADING,
    kind: UiMenuKind::Own,
    entries: &[
        UiMenuEntry::Item(UiActionId::ExportStems, None),
        UiMenuEntry::Item(UiActionId::ExportMultitrack, None),
        UiMenuEntry::Item(UiActionId::ExportClips, None),
        UiMenuEntry::Item(UiActionId::ExportGeneralMidi, None),
    ],
};

static EXPORT: UiMenu = UiMenu {
    title: PageName::EXPORT,
    kind: UiMenuKind::Own,
    entries: &[
        UiMenuEntry::Item(UiActionId::ExportLiveSet, None),
        UiMenuEntry::Under(&MIDI_EXPORT),
        UiMenuEntry::Item(UiActionId::ExportWav, None),
    ],
};

/// The menus on the bar, in its order.
pub static MENU_BAR: [UiMenu; 5] = [
    UiMenu {
        title: MSG_WINDOW_MENU_APP,
        kind: UiMenuKind::Own,
        entries: &[UiMenuEntry::Item(UiActionId::Quit, Some(UiShortcut::Command(Q)))],
    },
    UiMenu {
        title: MSG_WINDOW_MENU_FILE,
        kind: UiMenuKind::Own,
        entries: &[
            UiMenuEntry::Item(UiActionId::NewSet, Some(UiShortcut::Command(N))),
            UiMenuEntry::Item(UiActionId::Open, Some(UiShortcut::Command(O))),
            UiMenuEntry::Item(UiActionId::Save, Some(UiShortcut::Command(S))),
        ],
    },
    UiMenu {
        title: MSG_WINDOW_MENU_EDIT,
        kind: UiMenuKind::Own,
        entries: &[
            UiMenuEntry::Item(UiActionId::Undo, Some(UiShortcut::Command(Z))),
            UiMenuEntry::Item(UiActionId::Redo, Some(UiShortcut::ShiftCommand(Z))),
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
        entries: &[UiMenuEntry::Item(UiActionId::KeysList, Some(UiShortcut::ShiftCommand(SLASH)))],
    },
];

impl UiMenu {
    /// The actions this menu and the menus under it list, the system's items by their actions.
    pub fn actions(&self) -> Vec<UiActionId> {
        let entries = self.entries.iter().flat_map(|entry| match entry {
            UiMenuEntry::Item(action, _) => vec![*action],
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
pub fn exports() -> Vec<UiActionId> {
    EXPORT.actions()
}

/// The system's Edit items llamatron takes where no text box has the caret: those whose action applies here.
pub fn system_items_taken(window: &UiWindow) -> Vec<UiActionId> {
    let items = MENU_BAR.iter().flat_map(UiMenu::system_items).map(UiSystemItem::action);
    items.filter(|action| standing(window, *action) == UiActionStanding::Applies).collect()
}
