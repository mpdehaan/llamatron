// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The action of a page with sections that open and close (the Draws page's, a pattern's steps'), with the tracker's
//! keys (Space and ENTER): the section the cursor is on opens, or closes. It takes Space over the window's Play on a
//! section's row, as the tracker's pages do.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, ActionId, UserAction};
use crate::description::page::PageDescription;
use crate::keys::chords::KeyChord;
use crate::window::cursor_place::CursorPlace;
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

/// Whether the page shown has sections that open and close.
pub fn has_sections(window: &UxWindow) -> bool {
    matches!(window.describe_page(), PageDescription::Details(details) if !details.sections.is_empty())
}
