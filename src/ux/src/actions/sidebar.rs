// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's Patterns mode's actions, its foot's buttons: New first, with the tracker's key for adding a pattern;
//! Group, with the tracker's key, on a pattern's row; Ungroup, which the tracker presses on a group's tab, and which has
//! no key of its own in the sidebar, where Backspace deletes; and Sort. The other modes' (each mode's New, a song's
//! Load, Sort in Songs, Scales and Generators) join when their actions are built. None changes anything until the
//! window holds a set.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, ActionId, ActionStanding, UserAction};
use crate::keys::chords::KeyChord;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 4] = [
    UserAction::new(ActionId::New, ActionTitle::NEW, &[KeyChord::A]),
    UserAction::new(ActionId::Group, ActionTitle::GROUP, &[KeyChord::G]).when(on_pattern),
    UserAction::new(ActionId::Ungroup, ActionTitle::UNGROUP, &[]),
    UserAction::new(ActionId::Sort, ActionTitle::SORT, &[KeyChord::S]),
];

/// Applying where the sidebar's cursor is on a pattern's row.
fn on_pattern(window: &UxWindow) -> ActionStanding {
    applies_if(window.sidebar().list.cursor.is_some())
}
