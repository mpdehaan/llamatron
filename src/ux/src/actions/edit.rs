// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Edit menu: Undo, Redo, Cut, Copy, Paste and Delete, with the system's shortcuts and the tracker's Control
//! keys. The tracker's own keys for cutting, copying, pasting and deleting are a page's and a place's, and join each
//! action when it first acts on a set; until the window holds one, every item is greyed. Cut, Copy, Paste and Delete
//! are the system's own items (answer 1128), so that they act on the text of a text box; anywhere else the page passes
//! each to llamatron's action of the same name. Undo and Redo are llamatron's alone.

use llamatron_strings::text::window::{
    MSG_WINDOW_COPY, MSG_WINDOW_CUT, MSG_WINDOW_DELETE, MSG_WINDOW_PASTE, MSG_WINDOW_REDO,
    MSG_WINDOW_UNDO,
};
use serde::{Deserialize, Serialize};

use crate::actions::{
    greyed_everywhere, ActionId, ActionPlace, ActionStanding, MenuPlace, MenuShortcut, ShortcutKey,
    UserAction,
};
use crate::keys::chords::{KeyChord, KEY_CTRL_Y, KEY_CTRL_Z};
use crate::window::UxWindow;

/// The Edit menu's items that are the system's own, each standing for llamatron's action of the same name.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemItem {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl SystemItem {
    /// The system's item an action is, none where the action is llamatron's own.
    pub fn of(action: ActionId) -> Option<SystemItem> {
        match action {
            ActionId::Cut => Some(SystemItem::Cut),
            ActionId::Copy => Some(SystemItem::Copy),
            ActionId::Paste => Some(SystemItem::Paste),
            ActionId::Delete => Some(SystemItem::Delete),
            _ => None,
        }
    }
}

/// The system's items llamatron takes where no text box has the caret: those whose action applies here, the rest
/// greyed.
pub fn system_items_taken(window: &UxWindow) -> Vec<ActionId> {
    let is_taken = |action: &&UserAction| {
        SystemItem::of(action.id).is_some() && action.standing(window) == ActionStanding::Applies
    };
    UserAction::all().filter(is_taken).map(|action| action.id).collect()
}

const fn edit(
    id: ActionId,
    title: &'static str,
    keys: &'static [KeyChord],
    shortcut: Option<MenuShortcut>,
) -> UserAction {
    UserAction::new(id, title, keys, ActionPlace::Menu(MenuPlace::Edit, shortcut))
        .when(greyed_everywhere)
}

pub static ACTIONS: [UserAction; 6] = [
    edit(
        ActionId::Undo,
        MSG_WINDOW_UNDO,
        &[KEY_CTRL_Z],
        Some(MenuShortcut::command(ShortcutKey::Z)),
    ),
    edit(
        ActionId::Redo,
        MSG_WINDOW_REDO,
        &[KEY_CTRL_Y],
        Some(MenuShortcut::shifted_command(ShortcutKey::Z)),
    ),
    edit(ActionId::Cut, MSG_WINDOW_CUT, &[], Some(MenuShortcut::command(ShortcutKey::X))),
    edit(ActionId::Copy, MSG_WINDOW_COPY, &[], Some(MenuShortcut::command(ShortcutKey::C))),
    edit(ActionId::Paste, MSG_WINDOW_PASTE, &[], Some(MenuShortcut::command(ShortcutKey::V))),
    edit(ActionId::Delete, MSG_WINDOW_DELETE, &[], None),
];
