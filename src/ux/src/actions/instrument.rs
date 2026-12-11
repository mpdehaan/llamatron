// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The button bar of a track's Instrument side: Keyswitch map and Reset part, with the tracker's keys. No sample shows
//! the Instrument side yet, so the bar is drawn on none.

use llamatron_strings::text::labels::MSG_INSTRUMENT_SIDE;
use llamatron_strings::text::window::{MSG_WINDOW_KEYSWITCH_MAP, MSG_WINDOW_RESET_PART};

use crate::actions::{
    on_page, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::description::page::PageDescription;
use crate::keys::chords::{KEY_K, KEY_R};
use crate::window::UxWindow;

const ON_INSTRUMENT_BAR: ActionPlace = ActionPlace::Bar(ButtonBar::Instrument, BarGroup::Continues);

pub static ACTIONS: [UserAction; 2] = [
    UserAction::new(ActionId::KeyswitchMap, MSG_WINDOW_KEYSWITCH_MAP, &[KEY_K], ON_INSTRUMENT_BAR)
        .when(on_instrument_side),
    UserAction::new(ActionId::ResetPart, MSG_WINDOW_RESET_PART, &[KEY_R], ON_INSTRUMENT_BAR)
        .when(on_instrument_side),
];

/// An Instrument side action's standing: applying there, absent on any other page.
fn on_instrument_side(window: &UxWindow) -> ActionStanding {
    on_page(is_on_instrument_side(window), ActionStanding::Applies)
}

/// Whether the page shown is a track's, on its Instrument side.
pub fn is_on_instrument_side(window: &UxWindow) -> bool {
    let PageDescription::Details(details) = window.describe_page() else {
        return false;
    };
    details.sides.iter().any(|side| side.is_chosen && side.title == MSG_INSTRUMENT_SIDE)
}
