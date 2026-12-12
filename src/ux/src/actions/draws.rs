// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws page's action, with the tracker's keys (Space and ENTER): the section the cursor is on opens, or closes.
//! It takes Space over the window's Play there, as the tracker's Draws page does.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, ActionId, UserAction};
use crate::description::sidebar::ModeId;
use crate::keys::chords::KeyChord;
use crate::window::cursor_place::CursorPlace;
use crate::window::page_address::PageAddress;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 1] = [UserAction::new(
    ActionId::OpenOrCloseSection,
    ActionTitle::OPEN_OR_CLOSE_SECTION,
    &[KeyChord::SPACE, KeyChord::ENTER],
)
.when(|window| {
    let place = window.describe_page().cursor_place();
    applies_if(matches!(place, Some(CursorPlace::Section(_))))
})
.doing(|window, _| {
    window.open_or_close_section();
    Vec::new()
})];

/// Whether the page shown is a draw section's.
pub fn is_on_draws(window: &UxWindow) -> bool {
    matches!(window.page_address(), PageAddress::Item { mode: ModeId::Draws, .. })
}
