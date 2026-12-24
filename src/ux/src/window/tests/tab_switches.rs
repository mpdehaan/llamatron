// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The switch that a generator's tab of a track or a clip shows: a click on it switches the generator on or off, as one
//! undo step, and shows its tab.

use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_ENABLED_LABEL;

use crate::testing::constants::{TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The tests' track's page, and its clip's.
fn holders() -> Vec<UiDescriptionReader> {
    let mut on_track = UiDescriptionReader::new();
    assert!(on_track.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    let mut on_clip = UiDescriptionReader::new();
    assert!(on_clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double), "the clip opens");
    vec![on_track, on_clip]
}

/// The tabs of the page shown that have a switch, by their titles.
fn switched_tabs(reader: &UiDescriptionReader) -> Vec<String> {
    reader.tab_titles().into_iter().filter(|title| reader.is_tab_on(title).is_some()).collect()
}

/// A click on the switch of every tab that has one, from another tab, switches its generator the other way and shows
/// its tab, whose Enabled reads the same; another click switches it back, and Undo undoes each click.
#[test]
fn a_click_on_a_tabs_switch_switches_its_generator_and_shows_its_tab() {
    for mut reader in holders() {
        let tabs = switched_tabs(&reader);
        assert!(!tabs.is_empty(), "the page has generators' tabs");
        let first = reader.tab_titles().first().cloned().expect("the page has tabs");
        for tab in tabs {
            assert!(reader.click(&first, UiClickCount::Single));
            let before = reader.is_tab_on(&tab).expect("the tab has a switch");
            for is_on in [!before, before] {
                reader.click_tab_switch(&tab);
                assert_eq!(reader.is_tab_on(&tab), Some(is_on), "{tab}");
                assert_eq!(reader.chosen_tab(), Some(tab.as_str()));
                assert_eq!(reader.is_on(MSG_ENABLED_LABEL), Some(is_on), "{tab}");
            }
            for is_on in [!before, before] {
                reader.press(UNDO_KEY);
                assert_eq!(reader.is_tab_on(&tab), Some(is_on), "{tab} after Undo");
            }
        }
    }
}

/// A click on a tab's name, and Space with the cursor on the tab, switch nothing.
#[test]
fn a_click_on_a_tabs_name_and_space_on_the_tab_switch_nothing() {
    for mut reader in holders() {
        for tab in switched_tabs(&reader) {
            let before = reader.is_tab_on(&tab);
            assert!(reader.click(&tab, UiClickCount::Single));
            reader.press(Key::Space);
            assert_eq!(reader.is_tab_on(&tab), before, "{tab}");
        }
    }
}
