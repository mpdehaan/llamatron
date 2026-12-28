// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a part of a sound, with the Guitar's Hardware and Style: their names over the panel's columns; the click
//! and the keys that choose them, between the part's tile and the next; the arrows between a name and the settings over
//! and under it; the tab shown staying as a value, a page, a preset or an Undo changes, and gone with the type; no name,
//! heading or setting moving with Mode; and Reset part, which is of every tab.

use llamatron_session::input::key::Key;
use llamatron_strings::messages::MSG_RESET_QUESTION;
use llamatron_strings::synths::{
    MSG_FILTER_TAB, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL, MSG_PRESET_LABEL,
};
use llamatron_strings::{fill, named};

use crate::description::details::{UiColumnGroupDescription, UiDetailsDescription};
use crate::testing::constants::{ENGINE_FIELD, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::instrument_page::RESET_PART_KEY;
use crate::window::tests::presets::choose_in;

/// The Guitar and another type, as Type's picker names them.
const GUITAR: &str = "Guitar";
const BASIC: &str = "Basic";
/// The names of the Guitar's tabs, and the headings of each one's columns.
const HARDWARE: &str = "Hardware";
const STYLE: &str = "Style";
const TAB_HEADINGS: [(&str, [&str; 3]); 2] =
    [(HARDWARE, ["BODY", "PICKUPS", "STRINGS"]), (STYLE, ["PICKING", "FRETTING", "NOISES"])];
/// Mode's label and its choice of a bass; a dropdown and its choice that leaves the last column empty; and the first
/// settings of the two tabs.
const MODE: &str = "Mode";
const BASS: &str = "Bass";
const PICK_NOISE: &str = "Pick noise";
const PLAYED_WITH: &str = "Played with";
const FIRST_SETTINGS: [(&str, &str); 2] = [(HARDWARE, MODE), (STYLE, PLAYED_WITH)];
/// A number of each tab, and a preset with other settings than the first.
const NUMBERS: [(&str, &str); 2] = [(HARDWARE, "Tone"), (STYLE, "Hardness")];
const OTHER_PRESET: &str = "Electric: Bridge, light strings";
/// The keys that open the preview pattern's page, lower a number and undo.
const PREVIEW_PATTERN_KEY: Key = Key::Character('p');
const STEP_DOWN: Key = Key::Character('[');
const UNDO_KEY: Key = Key::Control('z');

/// The tests' track's Instrument page with Guitar chosen as its Type, on its first tab.
fn on_guitar() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    reader
}

/// Shows a tab by a click on its name.
fn show(reader: &mut UiDescriptionReader, tab: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "{tab} is a name on the page");
    assert_eq!(reader.chosen_tab(), Some(tab));
}

fn page(reader: &UiDescriptionReader) -> &UiDetailsDescription {
    reader.details().expect("the Instrument page is shown")
}

/// The group of columns under the names of the part's tabs; none where the panel shows no such names.
fn named_group(reader: &UiDescriptionReader) -> Option<&UiColumnGroupDescription> {
    page(reader).groups.iter().find(|group| group.part_tabs.is_some())
}

/// The names of the part's tabs in the panel, each with whether it is the one chosen.
fn part_tabs(reader: &UiDescriptionReader) -> Vec<(String, bool)> {
    let row = named_group(reader).and_then(|group| group.part_tabs.as_ref());
    let labels = row.into_iter().flat_map(|row| &row.labels);
    labels.map(|label| (label.title.clone(), label.is_chosen)).collect()
}

/// The headings of the columns under the names, from the left.
fn headings(reader: &UiDescriptionReader) -> Vec<String> {
    let columns = named_group(reader).into_iter().flat_map(|group| &group.columns);
    columns.filter_map(|column| column.heading.clone()).collect()
}

/// The title of the tile that the chosen tab is on.
fn chosen_tile(reader: &UiDescriptionReader) -> Option<&str> {
    page(reader).chosen_tab()?.tile.as_ref().map(|tile| tile.title.as_str())
}

#[test]
fn a_click_on_a_name_shows_that_tabs_columns_and_the_parts_tile_stays_chosen() {
    let mut reader = on_guitar();
    assert_eq!(reader.chosen_tab(), Some(HARDWARE), "the first, as the type is chosen");
    for (tab, shown) in TAB_HEADINGS {
        show(&mut reader, tab);
        let names = [HARDWARE, STYLE].map(|name| (name.to_string(), name == tab));
        assert_eq!(part_tabs(&reader), names);
        assert_eq!(headings(&reader), shown, "{tab}");
        assert!(reader.field(MSG_PART_TYPE_LABEL).is_some(), "{tab}: Type is on each");
        let tile = MSG_OSCILLATORS_TAB.to_uppercase();
        assert_eq!(chosen_tile(&reader), Some(tile.as_str()), "{tab}");
    }
}

#[test]
fn the_keys_of_tabs_go_through_a_parts_tabs_between_its_tile_and_the_next() {
    let mut reader = on_guitar();
    show(&mut reader, HARDWARE);
    for (key, chosen) in [
        (Key::Tab, STYLE),
        (Key::Tab, MSG_FILTER_TAB),
        (Key::ShiftTab, STYLE),
        (Key::ShiftTab, HARDWARE),
        (Key::Right, STYLE),
        (Key::Right, MSG_FILTER_TAB),
        (Key::Left, STYLE),
        (Key::Left, HARDWARE),
    ] {
        reader.press(key);
        assert_eq!(reader.chosen_tab(), Some(chosen), "{key:?}");
    }
}

#[test]
fn up_and_down_stop_on_the_name_of_the_tab_shown_between_the_settings_over_and_under_it() {
    for (tab, first) in FIRST_SETTINGS {
        let mut reader = on_guitar();
        show(&mut reader, tab);
        for (key, reached) in [
            (Key::Down, first),
            (Key::Up, tab),
            (Key::Up, MSG_PART_TYPE_LABEL),
            (Key::Down, tab),
            (Key::Up, MSG_PART_TYPE_LABEL),
            (Key::Up, ENGINE_FIELD),
            (Key::Down, tab),
        ] {
            reader.press(key);
            assert_eq!(reader.cursor_name().as_deref(), Some(reached), "{tab}: {key:?}");
        }
    }
}

/// Where each name of a tab, each column and each setting is, and the room that its column takes.
fn places(reader: &UiDescriptionReader) -> Vec<(String, usize, usize)> {
    let mut placed: Vec<_> =
        part_tabs(reader).into_iter().enumerate().map(|(at, (name, _))| (name, at, 0)).collect();
    let group = named_group(reader);
    for (at, column) in group.into_iter().flat_map(|group| &group.columns).enumerate() {
        let room = column.measure.label_cells + column.measure.value_cells;
        placed.push((column.heading.clone().unwrap_or_default(), at, room as usize));
        for (row, field) in column.fields.iter().enumerate() {
            placed.push((field.label.clone(), at, row));
        }
    }
    placed
}

/// Bass chosen as the Mode leaves each tab, each column and each setting that both modes have where it was, and Pick
/// noise gone, for a bass's fingers, leaves its column with its heading.
#[test]
fn a_change_of_mode_moves_no_name_no_column_and_no_setting() {
    for (tab, shown) in TAB_HEADINGS {
        let mut reader = on_guitar();
        show(&mut reader, tab);
        let electric = places(&reader);
        show(&mut reader, HARDWARE);
        assert!(reader.click(MODE, UiClickCount::Single), "Mode's dropdown opens");
        assert!(reader.click_subwindow_row(BASS), "{BASS} is offered");
        show(&mut reader, tab);
        assert_eq!(headings(&reader), shown, "{tab}");
        assert_eq!(reader.value(PICK_NOISE), None, "{tab}: a bass starts with fingers");
        let bass = places(&reader);
        for (name, column, row) in &electric {
            let after = bass.iter().find(|(other, _, _)| other == name);
            let is_unmoved = after.is_none_or(|(_, at, down)| (at, down) == (column, row));
            assert!(is_unmoved, "{tab}: {name} was at {column}, {row}, and is at {after:?}");
        }
    }
}

#[test]
fn the_tab_shown_stays_from_page_to_page_and_preset_to_preset_and_goes_with_its_type() {
    let mut reader = on_guitar();
    show(&mut reader, STYLE);
    reader.press(PREVIEW_PATTERN_KEY);
    assert_ne!(reader.chosen_tab(), Some(STYLE), "another page opens over it");
    reader.press(Key::Escape);
    assert_eq!(reader.chosen_tab(), Some(STYLE), "another page and back");
    choose_in(&mut reader, MSG_PRESET_LABEL, OTHER_PRESET);
    assert_eq!(reader.chosen_tab(), Some(STYLE), "another preset");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, BASIC);
    assert_eq!(reader.chosen_tab(), Some(MSG_OSCILLATORS_TAB), "a type of one tab");
    assert_eq!(part_tabs(&reader), [], "with no row of names");
    assert!(reader.field(MSG_PART_TYPE_LABEL).is_some(), "its settings are shown");
}

/// A number of a tab stepped down, and what it was before.
fn stepped_down(reader: &mut UiDescriptionReader, (tab, number): (&str, &str)) -> String {
    show(reader, tab);
    let before = reader.value(number).map(str::to_string).expect("the tab shows the number");
    assert!(reader.move_to(number), "the cursor reaches {number}");
    reader.press(STEP_DOWN);
    assert_ne!(reader.value(number), Some(before.as_str()), "{number} is stepped");
    before
}

#[test]
fn undo_of_a_change_on_a_tab_that_is_not_shown_takes_it_back_and_the_tab_shown_stays() {
    let mut reader = on_guitar();
    let [on_hardware, _] = NUMBERS;
    let before = stepped_down(&mut reader, on_hardware);
    show(&mut reader, STYLE);
    reader.press(UNDO_KEY);
    assert_eq!(reader.chosen_tab(), Some(STYLE));
    show(&mut reader, HARDWARE);
    assert_eq!(reader.value(on_hardware.1), Some(before.as_str()));
}

#[test]
fn reset_part_on_either_tab_asks_once_and_puts_back_the_settings_of_both() {
    for (tab, _) in NUMBERS {
        let mut reader = on_guitar();
        let before = NUMBERS.map(|number| stepped_down(&mut reader, number));
        show(&mut reader, tab);
        reader.press(Key::Down);
        reader.press(RESET_PART_KEY);
        let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, MSG_OSCILLATORS_TAB.into())]);
        assert_eq!(reader.subwindow_title(), Some(asked.as_str()), "{tab}");
        reader.press(Key::Enter);
        assert!(!reader.is_subwindow_open(), "{tab}: it asks once");
        for ((of_tab, number), before) in NUMBERS.into_iter().zip(&before) {
            show(&mut reader, of_tab);
            assert_eq!(reader.value(number), Some(before.as_str()), "{tab}: {number}");
        }
    }
}
