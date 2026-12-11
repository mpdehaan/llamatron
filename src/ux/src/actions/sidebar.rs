// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons at the sidebar's foot, beside the Patterns mode's group dropdown: New first, with the tracker's key for
//! adding a pattern; Group, with the tracker's key, on a pattern's row; Ungroup, which the tracker presses on a group's
//! tab, and which has no key of its own in the sidebar, where Backspace deletes; and Sort. Only the Patterns mode
//! shows them yet; the other modes' buttons (each mode's New, a song's Load, Sort in Songs, Scales and Generators) join
//! when their actions are built. None changes anything until the window holds a set.

use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::window::{
    MSG_WINDOW_GROUP, MSG_WINDOW_NEW, MSG_WINDOW_SORT, MSG_WINDOW_UNGROUP,
};

use crate::actions::{
    applies_if, on_page, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::keys::chords::{KEY_A, KEY_G, KEY_S};
use crate::window::UxWindow;

const AT_SIDEBARS_FOOT: ActionPlace = ActionPlace::Bar(ButtonBar::SidebarFoot, BarGroup::Continues);

pub static ACTIONS: [UserAction; 4] = [
    UserAction::new(ActionId::New, MSG_WINDOW_NEW, &[KEY_A], AT_SIDEBARS_FOOT).when(in_patterns),
    UserAction::new(ActionId::Group, MSG_WINDOW_GROUP, &[KEY_G], AT_SIDEBARS_FOOT)
        .when(|window| on_page(is_in_patterns(window), applies_if(is_on_pattern(window)))),
    UserAction::new(ActionId::Ungroup, MSG_WINDOW_UNGROUP, &[], AT_SIDEBARS_FOOT).when(in_patterns),
    UserAction::new(ActionId::Sort, MSG_WINDOW_SORT, &[KEY_S], AT_SIDEBARS_FOOT).when(in_patterns),
];

/// Applying in the Patterns mode, absent in every other.
fn in_patterns(window: &UxWindow) -> ActionStanding {
    on_page(is_in_patterns(window), ActionStanding::Applies)
}

/// Whether the sidebar shows its Patterns mode.
fn is_in_patterns(window: &UxWindow) -> bool {
    let modes = window.sidebar().modes;
    modes.iter().any(|mode| mode.is_chosen && mode.title == PageName::PATTERNS)
}

/// Whether the sidebar's cursor is on a pattern's row.
fn is_on_pattern(window: &UxWindow) -> bool {
    window.sidebar().list.cursor.is_some()
}
