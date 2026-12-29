// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tab and Shift+Tab show the tab after and before on every page and dialog with tabs, and PgUp and PgDn scroll what is
//! shown in place of showing tabs (3678).

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;

use crate::description::window::UiScroll;
use crate::testing::constants::{JUMP_KEY, MANIPULATE_KEY, TEST_SCENE, TEST_TRACK};
use crate::testing::{subwindow_tabs, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

/// The key that opens the set's page.
const SETTINGS_KEY: Key = Key::Control('f');

/// A pattern's page, opened from its clip.
fn on_pattern() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single));
    reader.press(JUMP_KEY);
    reader
}

/// Each page of fields with tabs as a person opens it, by name: a track's, a scene's, a clip's, the set's and the song
/// wizard's.
fn pages_of_fields() -> Vec<(&'static str, UiDescriptionReader)> {
    let mut track = UiDescriptionReader::new();
    assert!(track.click(TEST_TRACK, UiClickCount::Double));
    let mut scene = UiDescriptionReader::new();
    assert!(scene.click(TEST_SCENE, UiClickCount::Double));
    let mut clip = UiDescriptionReader::new();
    assert!(clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    let mut set = UiDescriptionReader::new();
    set.press(SETTINGS_KEY);
    let mut wizard = UiDescriptionReader::new();
    wizard.send(choose(Command::SongWizard));
    vec![
        ("a track's", track),
        ("a scene's", scene),
        ("a clip's", clip),
        ("the set's", set),
        ("the song wizard's", wizard),
    ]
}

/// The tabs of the dialog open and the one shown.
fn dialog_tabs(reader: &UiDescriptionReader) -> (Vec<String>, Option<String>) {
    reader.subwindow().map(subwindow_tabs).unwrap_or_default()
}

/// The titles a key shows, pressed once for each of a row's tabs.
fn shown_by(
    reader: &mut UiDescriptionReader,
    key: Key,
    row: fn(&UiDescriptionReader) -> (Vec<String>, Option<String>),
) -> Vec<String> {
    let count = row(reader).0.len();
    let press = |_| {
        reader.press(key);
        row(reader).1.unwrap_or_default()
    };
    (0..count).map(press).collect()
}

/// The titles after the one at a place, in the row's order and round to it, and the titles before it, round to it.
fn titles_round(titles: &[String], at: usize) -> (Vec<String>, Vec<String>) {
    let mut after = titles.to_vec();
    after.rotate_left(at + 1);
    let mut before: Vec<String> = titles.iter().rev().cloned().collect();
    before.rotate_left(titles.len() - at);
    (after, before)
}

/// Tab and Shift+Tab, pressed as often as a row has tabs, show each of its tabs, in the row's order and back, round to
/// the one shown first.
fn check_row(
    (name, reader): (&str, &mut UiDescriptionReader),
    row: fn(&UiDescriptionReader) -> (Vec<String>, Option<String>),
) {
    let (titles, shown) = row(reader);
    assert!(titles.len() > 1, "{name} has tabs: {titles:?}");
    let at = titles.iter().position(|title| Some(title) == shown.as_ref());
    let (after, before) = titles_round(&titles, at.expect("one of them is shown"));
    assert_eq!(shown_by(reader, Key::Tab, row), after, "Tab on {name}");
    assert_eq!(shown_by(reader, Key::ShiftTab, row), before, "Shift+Tab on {name}");
}

/// Tab shows the next tab, and Shift+Tab the one before, on every page with tabs.
#[test]
fn tab_and_shift_tab_show_the_tabs_of_every_page_with_tabs() {
    let mut pages = pages_of_fields();
    pages.push(("a pattern's", on_pattern()));
    for (name, mut reader) in pages {
        let row = |reader: &UiDescriptionReader| {
            (reader.tab_titles(), reader.chosen_tab().map(str::to_string))
        };
        check_row((&format!("{name} page"), &mut reader), row);
    }
}

/// Tab and Shift+Tab show the tabs of a dialog with tabs, Help and the Manipulate picker.
#[test]
fn tab_and_shift_tab_show_the_tabs_of_every_dialog_with_tabs() {
    let mut help = UiDescriptionReader::new();
    help.press(Key::F1);
    let mut manipulations = on_pattern();
    manipulations.press(MANIPULATE_KEY);
    for (name, reader) in [("Help", &mut help), ("the Manipulate picker", &mut manipulations)] {
        check_row((name, reader), dialog_tabs);
    }
}

/// PgDn and PgUp scroll Arrange, a page with tabs and a dialog with tabs down and up, the tab shown staying.
#[test]
fn pgup_and_pgdn_scroll_what_is_shown_and_show_no_other_tab() {
    let tabs_shown = |reader: &UiDescriptionReader| {
        (reader.chosen_tab().map(str::to_string), dialog_tabs(reader).1)
    };
    let mut help = UiDescriptionReader::new();
    help.press(Key::F1);
    let mut shown = pages_of_fields();
    shown.extend([("Arrange's", UiDescriptionReader::new()), ("Help's", help)]);
    for (name, mut reader) in shown {
        let before = tabs_shown(&reader);
        for (key, way) in [(Key::PageDown, UiScroll::Down), (Key::PageUp, UiScroll::Up)] {
            reader.press(key);
            assert_eq!(reader.scrolled(), Some(way), "{key:?} on {name} page");
            assert_eq!(tabs_shown(&reader), before, "{key:?} on {name} page shows no other tab");
        }
        reader.read();
        assert_eq!(reader.scrolled(), None, "{name} page scrolls once a press");
    }
}
