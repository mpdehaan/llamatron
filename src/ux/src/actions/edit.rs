// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Edit menu: Undo, Redo, Cut, Copy, Paste and Delete, with the system's shortcuts and the tracker's Control
//! keys. The tracker's own keys for cutting, copying, pasting and deleting are a page's and a place's, and join each
//! action when it first acts on a set; until the window holds one, every item is greyed.

use llamatron_strings::text::window::{
    MSG_WINDOW_COPY, MSG_WINDOW_CUT, MSG_WINDOW_DELETE, MSG_WINDOW_PASTE, MSG_WINDOW_REDO,
    MSG_WINDOW_UNDO,
};

use crate::actions::{
    greyed_everywhere, ActionId, ActionPlace, MenuPlace, MenuShortcut, ShortcutKey, UserAction,
};
use crate::keys::chords::{KeyChord, KEY_CTRL_Y, KEY_CTRL_Z};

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
