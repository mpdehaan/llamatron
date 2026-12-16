// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side's actions, with the tracker's keys: Reset part puts back the part of the sound under the
//! cursor, after asking, where the cursor is on one; Keyswitch map is not built yet.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, UiActionId, UiUserAction};
use crate::description::details::UiTabId;
use crate::description::page::UiPageDescription;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 2] = [
    UiUserAction::new(UiActionId::KeyswitchMap, ActionTitle::KEYSWITCH_MAP, &[Key::Character('k')]),
    UiUserAction::new(UiActionId::ResetPart, ActionTitle::RESET_PART, &[Key::Character('r')])
        .when(|window| applies_if(window.reset_under_cursor().is_some()))
        .doing(|window, _| window.ask_reset_part()),
];

/// Whether the page shown is a track's, on its Instrument side; no other page is described to tell.
pub fn is_on_instrument_side(window: &UiWindow) -> bool {
    if !matches!(window.page_address(), PageAddress::Track { .. }) {
        return false;
    }
    let UiPageDescription::Details(details) = &*window.describe_page() else {
        return false;
    };
    details.sides.iter().any(|side| side.is_chosen && side.id == UiTabId::InstrumentSide)
}
