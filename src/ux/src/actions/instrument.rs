// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side's actions: Keyswitch map and Reset part, with the tracker's keys, not built yet.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{ActionId, UserAction};
use crate::description::details::TabId;
use crate::description::page::PageDescription;
use crate::keys::chords::KeyChord;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 2] = [
    UserAction::new(ActionId::KeyswitchMap, ActionTitle::KEYSWITCH_MAP, &[KeyChord::K]),
    UserAction::new(ActionId::ResetPart, ActionTitle::RESET_PART, &[KeyChord::R]),
];

/// Whether the page shown is a track's, on its Instrument side.
pub fn is_on_instrument_side(window: &UxWindow) -> bool {
    let PageDescription::Details(details) = window.describe_page() else {
        return false;
    };
    details.sides.iter().any(|side| side.is_chosen && side.id == TabId::InstrumentSide)
}
