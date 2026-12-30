// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A few words beside each choice in an open list of a generator's setting, that say what the choice does, as the Mode
//! of a Chords has them.

use llamatron_model::objects::generators::chords;
use llamatron_model::objects::generators::constants::generators;

use crate::testing::live_pages::reader_on_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// Each mode of a Chords in its list's order, and what the list says beside it.
const CHORDS_MODES: [[&str; 2]; 3] = [
    [chords::MSG_AUTOCHORD_NAME, chords::MSG_AUTOCHORD_SAID],
    [chords::MSG_FOLLOW_PROGRESSION_NAME, chords::MSG_FOLLOW_PROGRESSION_SAID],
    [chords::MSG_VOICING_NAME, chords::MSG_VOICING_SAID],
];

/// The open list of a field, each row by its choice and the words beside it.
fn opened_list(reader: &mut UiDescriptionReader, label: &str) -> Vec<Vec<String>> {
    assert!(reader.click(label, UiClickCount::Single), "{label} opens its list");
    reader.subwindow_cells()
}

/// A Chords' Mode says beside each mode what it does, and a mode picked from the list is the field's value without those
/// words.
#[test]
fn a_chords_mode_list_says_what_each_mode_does() {
    let mut reader = reader_on_generator(generators::CHORDS);
    assert_eq!(opened_list(&mut reader, chords::MSG_MODE_LABEL), CHORDS_MODES);
    assert!(reader.click_subwindow_row(chords::MSG_AUTOCHORD_NAME));
    let shown = reader.field(chords::MSG_MODE_LABEL).map(|field| field.value_text.clone());
    assert_eq!(shown.as_deref(), Some(chords::MSG_AUTOCHORD_NAME));
}
