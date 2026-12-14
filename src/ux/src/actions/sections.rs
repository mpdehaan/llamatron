// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The action of a page with sections that open and close (the Draws page's, a pattern's steps'), with the tracker's
//! keys (Space and ENTER): the section the cursor is on opens, or closes. It takes Space over the window's Play on a
//! section's row, as the tracker's pages do.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, UiActionId, UiUserAction};
use crate::description::page::UiPageDescription;
use crate::keys::chords::UiKeyChord;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 1] = [UiUserAction::new(
    UiActionId::OpenOrCloseSection,
    ActionTitle::OPEN_OR_CLOSE_SECTION,
    &[UiKeyChord::SPACE, UiKeyChord::ENTER],
)
.when(|window| {
    let place = window.describe_page().cursor_place();
    applies_if(matches!(place, Some(UiCursorPlace::Section(_))))
})
.doing(|window, _| {
    window.open_or_close_section();
    Vec::new()
})];

/// Whether the page shown has sections that open and close, which only a pattern's page has; no other page is described
/// to tell.
pub fn has_sections(window: &UiWindow) -> bool {
    window.page_address().is_pattern()
        && matches!(&*window.describe_page(), UiPageDescription::Details(details) if !details.sections.is_empty())
}
