// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pickers searched by typing, as a person types: the list narrows to the choices whose names contain what is typed,
//! Bksp takes the last letter away, and ENTER chooses the row the cursor is on.

use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::{PageName, MSG_GROOVE_LABEL};
use llamatron_strings::text::window::MSG_WINDOW_FILTER_PLACEHOLDER;

use super::ARRANGE_KEY;
use crate::testing::constants::{
    COPY_ITEM_KEY, JUMP_KEY, KIT_TRACK, MANIPULATE_KEY, TEST_SCENE, TEST_TRACK,
};
use crate::testing::{subwindow_tabs, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// How many letters of a choice's name a test types.
const TYPED_LETTERS: usize = 3;
/// The factory groove that a test copies.
const COPIED_GROOVE: &str = "8th swing 58";

/// Type a text a key at a time.
pub(super) fn type_text(reader: &mut UiDescriptionReader, text: &str) {
    for letter in text.chars() {
        reader.press(Key::Character(letter));
    }
}

/// The first letters and digits of a name's last word, by their lower case, as the keys type them.
fn typed_of(name: &str) -> String {
    let word = name.split(' ').next_back().unwrap_or(name);
    let typed = word.to_lowercase();
    typed.chars().filter(char::is_ascii_alphanumeric).take(TYPED_LETTERS).collect()
}

/// The names among some that contain a text, whatever their letters' case.
fn containing(names: &[String], text: &str) -> Vec<String> {
    names.iter().filter(|name| name.to_lowercase().contains(text)).cloned().collect()
}

/// The reader with the dropdown of a scene's Groove open, and its rows, in a set with a groove of its own, the copy of a
/// factory groove, so that the dropdown is long enough to be searched.
fn on_groove_dropdown() -> (UiDescriptionReader, Vec<String>) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::GROOVES));
    assert!(reader.click(COPIED_GROOVE, UiClickCount::Single));
    reader.press(COPY_ITEM_KEY);
    reader.press(ARRANGE_KEY);
    let scene = reader.scene_header(TEST_SCENE).expect("Arrange shows the scene");
    assert!(reader.click_place(&scene, UiClickCount::Double));
    assert!(reader.move_to(MSG_GROOVE_LABEL));
    reader.press(Key::Enter);
    let rows = reader.subwindow_rows();
    assert!(!rows.is_empty(), "ENTER opens the grooves");
    (reader, rows)
}

/// The reader with the manipulations of a track's pattern open.
fn on_manipulations(track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(track, TEST_SCENE, UiClickCount::Single));
    reader.press(JUMP_KEY);
    reader.press(MANIPULATE_KEY);
    assert!(reader.is_subwindow_open(), "M opens the manipulations");
    reader
}

/// What the line a picker's search is typed on shows: the text typed, and the rows of its list, those hidden counted.
fn search_shown(reader: &UiDescriptionReader) -> (String, usize) {
    let line = reader.search_line().expect("the picker is searched by typing");
    assert_eq!(line.placeholder, MSG_WINDOW_FILTER_PLACEHOLDER);
    let hidden = usize::try_from(line.hidden_rows).expect("a list's rows");
    (line.text.clone(), reader.subwindow_rows().len() + hidden)
}

/// Letters typed in a dropdown narrow it to the choices whose names contain them, the line over it showing what is
/// typed and the list the room of every row, each Bksp widens it by a letter, and ENTER chooses the row the cursor is
/// on.
#[test]
fn typing_in_a_dropdown_narrows_it_and_enter_chooses_what_is_left() {
    let (mut reader, rows) = on_groove_dropdown();
    let sought = rows.last().expect("the dropdown has choices").clone();
    let typed = typed_of(&sought);
    assert_eq!(search_shown(&reader), (String::new(), rows.len()));
    type_text(&mut reader, &typed);
    assert_eq!(search_shown(&reader), (typed.clone(), rows.len()));
    let left = containing(&rows, &typed);
    assert!(left.len() < rows.len(), "{typed} is not in every name");
    assert_eq!(reader.subwindow_rows(), left, "{typed} narrows the list");
    for _ in typed.chars() {
        reader.press(Key::Backspace);
    }
    assert_eq!(reader.subwindow_rows(), rows, "Bksp widens it again");
    assert!(reader.is_subwindow_open(), "Bksp closes nothing");
    type_text(&mut reader, &typed);
    for _ in 1..left.len() {
        reader.press(Key::Down);
    }
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "ENTER chooses");
    assert_eq!(reader.value(MSG_GROOVE_LABEL), Some(sought.as_str()));
}

/// A name typed in a picker of tabs is searched for in every tab: the manipulations shown are the first tab's that
/// contain it, and Tab goes on to each other tab that contains it, passing the tabs that do not, on a melodic pattern
/// and on a kit's.
#[test]
fn typing_in_a_picker_of_tabs_finds_a_choice_in_any_tab() {
    for track in [TEST_TRACK, KIT_TRACK] {
        let every = manipulations_by_tab(track);
        let last = every
            .last()
            .and_then(|manipulations| manipulations.last())
            .expect("the manipulations are in tabs");
        let typed = typed_of(last);
        let left = every.iter().map(|manipulations| containing(manipulations, &typed));
        let left: Vec<Vec<String>> =
            left.filter(|manipulations| !manipulations.is_empty()).collect();
        let mut reader = on_manipulations(track);
        type_text(&mut reader, &typed);
        for manipulations in &left {
            assert_eq!(reader.subwindow_rows(), *manipulations, "{track}: {typed}");
            reader.press(Key::Tab);
        }
        assert_eq!(reader.subwindow_rows(), left[0], "{track}: Tab goes round");
    }
}

/// The manipulations of a track's pattern, each tab's in the order of the tabs.
fn manipulations_by_tab(track: &str) -> Vec<Vec<String>> {
    let mut reader = on_manipulations(track);
    let titles = reader.subwindow().map(subwindow_tabs).unwrap_or_default().0;
    let mut every = Vec::new();
    for title in titles {
        assert!(reader.click_subwindow_tab(&title));
        every.push(reader.subwindow_rows());
    }
    every
}
