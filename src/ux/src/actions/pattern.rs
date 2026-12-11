// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's button bar, with the tracker's keys: Steps or piano roll alone first; then Insert step, Remove
//! step, Size, Munge, Reconfigure, Load over, Chord, Keyswitch and Grab together; then Split, Sharp or flat and Entry
//! size, the piano roll's alone. The bar stands on a pattern's page; Steps or piano roll shows the page's other view,
//! and the others are not built yet.

use llamatron_strings::text::window::{
    MSG_WINDOW_CHORD, MSG_WINDOW_ENTRY_SIZE, MSG_WINDOW_GRAB, MSG_WINDOW_INSERT_STEP,
    MSG_WINDOW_KEYSWITCH, MSG_WINDOW_LOAD_OVER, MSG_WINDOW_MUNGE, MSG_WINDOW_RECONFIGURE,
    MSG_WINDOW_REMOVE_STEP, MSG_WINDOW_SHARP_OR_FLAT, MSG_WINDOW_SIZE, MSG_WINDOW_SPLIT,
    MSG_WINDOW_STEPS_OR_PIANO_ROLL,
};

use crate::actions::{
    on_page, ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction,
};
use crate::keys::chords::{
    KeyChord, KEY_D, KEY_E, KEY_G, KEY_H, KEY_I, KEY_K, KEY_M, KEY_O, KEY_PERIOD, KEY_R, KEY_S,
    KEY_TAB, KEY_X,
};
use crate::window::UxWindow;

/// A button of the pattern bar, standing on a pattern's page.
const fn on_pattern_bar(
    id: ActionId,
    title: &'static str,
    keys: &'static [KeyChord],
    group: BarGroup,
) -> UserAction {
    UserAction::new(id, title, keys, ActionPlace::Bar(ButtonBar::Pattern, group))
        .when(on_pattern_page)
}

pub static ACTIONS: [UserAction; 13] = [
    on_pattern_bar(
        ActionId::StepsOrPianoRoll,
        MSG_WINDOW_STEPS_OR_PIANO_ROLL,
        &[KEY_TAB],
        BarGroup::Starts,
    )
    .doing(|window| {
        window.show_next_view();
        Vec::new()
    }),
    on_pattern_bar(ActionId::InsertStep, MSG_WINDOW_INSERT_STEP, &[KEY_I], BarGroup::Starts),
    on_pattern_bar(ActionId::RemoveStep, MSG_WINDOW_REMOVE_STEP, &[KEY_D], BarGroup::Continues),
    on_pattern_bar(ActionId::Size, MSG_WINDOW_SIZE, &[KEY_S], BarGroup::Continues),
    on_pattern_bar(ActionId::Munge, MSG_WINDOW_MUNGE, &[KEY_M], BarGroup::Continues),
    on_pattern_bar(ActionId::Reconfigure, MSG_WINDOW_RECONFIGURE, &[KEY_R], BarGroup::Continues),
    on_pattern_bar(ActionId::LoadOver, MSG_WINDOW_LOAD_OVER, &[KEY_O], BarGroup::Continues),
    on_pattern_bar(ActionId::Chord, MSG_WINDOW_CHORD, &[KEY_H], BarGroup::Continues),
    on_pattern_bar(ActionId::Keyswitch, MSG_WINDOW_KEYSWITCH, &[KEY_K], BarGroup::Continues),
    on_pattern_bar(ActionId::Grab, MSG_WINDOW_GRAB, &[KEY_G], BarGroup::Continues),
    on_pattern_bar(ActionId::Split, MSG_WINDOW_SPLIT, &[KEY_X], BarGroup::Starts),
    on_pattern_bar(
        ActionId::SharpOrFlat,
        MSG_WINDOW_SHARP_OR_FLAT,
        &[KEY_PERIOD],
        BarGroup::Continues,
    ),
    on_pattern_bar(ActionId::EntrySize, MSG_WINDOW_ENTRY_SIZE, &[KEY_E], BarGroup::Continues),
];

/// Applying on a pattern's page, absent on any other.
fn on_pattern_page(window: &UxWindow) -> ActionStanding {
    on_page(window.page_address().is_pattern(), ActionStanding::Applies)
}
