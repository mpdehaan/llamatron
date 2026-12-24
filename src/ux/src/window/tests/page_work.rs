// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much a key on an instrument's page works out before it is answered, counted and not timed: the tabs of the page,
//! which take the most of an answer's time, once where the key changes the page and never where only the cursor moves.

use llamatron_model::pages::page::times_tabs_built;
use llamatron_session::input::key::Key;

use crate::testing::constants::{KIT_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;

const STEP_UP: Key = Key::Character(']');
/// The keys that change what the page shows: a setting's step, taken back, and another tab.
const CHANGING_KEYS: [Key; 4] = [STEP_UP, Key::Character('['), Key::Tab, Key::ShiftTab];
/// The arrows from a tile to a setting that steps.
const ARROWS_TO_A_SETTING: usize = 3;

/// How many times the page's tabs are worked out from a key to the end of its answer.
fn times_built_by(reader: &mut UiDescriptionReader, key: Key) -> usize {
    let before = times_tabs_built();
    reader.press(key);
    times_tabs_built() - before
}

#[test]
fn a_key_on_an_instruments_page_works_out_its_tabs_once_and_an_arrow_among_its_settings_never() {
    for track in [TEST_TRACK, KIT_TRACK] {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.open_instrument(track), "{track} has an Instrument page");
        for arrow in [Key::Down; ARROWS_TO_A_SETTING] {
            assert_eq!(times_built_by(&mut reader, arrow), 0, "{track}: {arrow:?}");
        }
        for key in CHANGING_KEYS {
            assert_eq!(times_built_by(&mut reader, key), 1, "{track}: {key:?}");
        }
    }
}
