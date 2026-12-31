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

/// A tab of a track's Instrument page that shows a modulator.
const MODULATOR: &str = "Mod 1";

/// The tests' track's page, and its clip's.
fn holders() -> Vec<UiDescriptionReader> {
    let mut on_track = UiDescriptionReader::new();
    on_track.click(TEST_TRACK, UiClickCount::Double);
    let mut on_clip = UiDescriptionReader::new();
    on_clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    vec![on_track, on_clip]
}

/// The tabs of the page shown that have a switch, by their titles.
fn switched_tabs(reader: &UiDescriptionReader) -> Vec<String> {
    reader.tab_titles().into_iter().filter(|title| reader.has_tab_switch(title)).collect()
}

/// The fields that a switch turns off, each by its label and its value.
fn shown_values(reader: &UiDescriptionReader, switch: &str) -> Vec<(String, String)> {
    let fields = reader.switched_fields(switch);
    fields.iter().map(|field| (field.label.clone(), field.value_text.clone())).collect()
}

/// Whether every field that a switch turns off, or none of them, is off.
fn are_fields_off(reader: &UiDescriptionReader, switch: &str) -> Option<bool> {
    let fields = reader.switched_fields(switch);
    let off = fields.iter().filter(|field| field.is_switched_off).count();
    (off == 0 || off == fields.len()).then_some(off > 0)
}

/// Each switch over some fields, in the heading of a generator's box and of a scene's fade, at the top of a generator's
/// tab and of a modulator: off, it turns its own fields off, which show their values and which no cursor goes to, and on,
/// it turns them on; a tab is on where any of its switches is.
#[test]
fn a_switch_turns_the_fields_it_covers_on_and_off() {
    let every_tab = |reader: UiDescriptionReader| (reader.tab_titles(), reader);
    let mut on_instrument = UiDescriptionReader::new();
    on_instrument.open_instrument(TEST_TRACK);
    let modulator = (vec![MODULATOR.to_string()], on_instrument);
    let mut on_scene = UiDescriptionReader::new();
    on_scene.click(TEST_SCENE, UiClickCount::Double);
    let pages = holders().into_iter().chain([on_scene]);
    let mut seen = 0;
    for (tabs, mut reader) in pages.map(every_tab).chain([modulator]) {
        for tab in tabs {
            reader.click(&tab, UiClickCount::Single);
            let switches = reader.switches();
            for switch in &switches {
                reader.turn_off(switch);
            }
            for switch in switches {
                assert_ne!(reader.is_tab_on(&tab), Some(true), "{tab} with {switch} off");
                assert_eq!(are_fields_off(&reader, &switch), Some(true), "{tab}: {switch}");
                let (values, cursor) = (shown_values(&reader, &switch), reader.cursor());
                reader.click_switched_fields(&switch);
                assert_eq!(reader.cursor(), cursor, "{tab}: no click reaches what {switch} covers");
                reader.turn_on(&switch);
                assert_eq!(are_fields_off(&reader, &switch), Some(false), "{tab}: {switch}");
                assert_eq!(shown_values(&reader, &switch), values, "{tab}: {switch}");
                assert_ne!(reader.is_tab_on(&tab), Some(false), "{tab} with {switch} on");
                reader.turn_off(&switch);
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "some tabs have a switch");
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
            reader.click(&first, UiClickCount::Single);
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
            reader.click(&tab, UiClickCount::Single);
            reader.press(Key::Space);
            assert_eq!(reader.is_tab_on(&tab), before, "{tab}");
        }
    }
}
