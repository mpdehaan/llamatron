// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pickers searched by typing, as a person types: the list narrows to the choices whose names hold what is typed, Bksp
//! takes the last letter away, and ENTER chooses the row the cursor is on.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::MSG_GROOVE_LABEL;
use llamatron_strings::text::window::MSG_WINDOW_FILTER_PLACEHOLDER;

use crate::testing::constants::{
    JUMP_KEY, KIT_TRACK, MUNGE_KEY, NO_CHOICE, TEST_SCENE, TEST_TRACK,
};
use crate::testing::{subwindow_tabs, UiDescriptionReader};
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};

/// How many letters of a choice's name a test types.
const TYPED_LETTERS: usize = 3;

/// Type a text a key at a time.
fn type_text(reader: &mut UiDescriptionReader, text: &str) {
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

/// The names among some that hold a text, whatever their letters' case.
fn holding(names: &[String], text: &str) -> Vec<String> {
    names.iter().filter(|name| name.to_lowercase().contains(text)).cloned().collect()
}

/// The reader with the dropdown of a scene's Groove open, and its rows.
fn on_groove_dropdown() -> (UiDescriptionReader, Vec<String>) {
    let mut reader = UiDescriptionReader::new();
    let scene = reader.scene_header(TEST_SCENE).expect("Arrange shows the scene");
    assert!(reader.click_place(&scene, UiClickCount::Double));
    assert!(reader.move_to(MSG_GROOVE_LABEL));
    reader.press(Key::Enter);
    let rows = reader.subwindow_rows();
    assert!(!rows.is_empty(), "ENTER opens the grooves");
    (reader, rows)
}

/// The reader with the munges of a track's pattern open.
fn on_munges(track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(track, TEST_SCENE, UiClickCount::Single));
    reader.press(JUMP_KEY);
    reader.press(MUNGE_KEY);
    assert!(reader.is_subwindow_open(), "M opens the munges");
    reader
}

/// What the line a picker's search is typed on shows: the text typed, and the rows of its list, those hidden counted.
fn search_shown(reader: &UiDescriptionReader) -> (String, usize) {
    let line = reader.search_line().expect("the picker is searched by typing");
    assert_eq!(line.placeholder, MSG_WINDOW_FILTER_PLACEHOLDER);
    let hidden = usize::try_from(line.hidden_rows).expect("a list's rows");
    (line.text.clone(), reader.subwindow_rows().len() + hidden)
}

/// Letters typed in a dropdown narrow it to the choices whose names hold them, the line over it showing what is typed
/// and the list the room of every row, each Bksp widens it by a letter, and ENTER chooses the row the cursor is on
/// (3679).
#[test]
fn typing_in_a_dropdown_narrows_it_and_enter_chooses_what_is_left() {
    let (mut reader, rows) = on_groove_dropdown();
    let sought = rows.last().expect("the dropdown has choices").clone();
    let typed = typed_of(&sought);
    assert_eq!(search_shown(&reader), (String::new(), rows.len()));
    type_text(&mut reader, &typed);
    assert_eq!(search_shown(&reader), (typed.clone(), rows.len()));
    let left = holding(&rows, &typed);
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

/// The songs' dropdown is not searched by typing, its letters its own keys: a letter with no job there changes nothing.
#[test]
fn typing_in_the_songs_dropdown_searches_nothing() {
    let mut reader = UiDescriptionReader::new();
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Songs }));
    let songs = reader.subwindow_rows();
    assert!(!songs.is_empty(), "the songs' dropdown opens");
    assert!(reader.search_line().is_none());
    type_text(&mut reader, NO_CHOICE);
    assert_eq!(reader.subwindow_rows(), songs);
}

/// Where no choice holds what is typed the list is empty and ENTER chooses nothing; ESC closes it, the field as it
/// was.
#[test]
fn enter_chooses_nothing_where_no_choice_holds_what_is_typed() {
    let (mut reader, _) = on_groove_dropdown();
    let before = reader.value(MSG_GROOVE_LABEL).map(str::to_string);
    let revision = reader.window().session.document.revision();
    type_text(&mut reader, NO_CHOICE);
    assert!(reader.subwindow_rows().is_empty());
    reader.press(Key::Enter);
    assert!(reader.is_subwindow_open(), "ENTER chooses nothing");
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open(), "ESC closes it");
    assert_eq!(reader.value(MSG_GROOVE_LABEL).map(str::to_string), before);
    assert_eq!(reader.window().session.document.revision(), revision);
}

/// A name typed in a picker of tabs is sought in every tab: the munges shown are the first tab's that hold it, and Tab
/// goes on to each other tab that holds it, passing the tabs that do not, on a melodic pattern and on a kit's.
#[test]
fn typing_in_a_picker_of_tabs_finds_a_choice_in_any_tab() {
    for track in [TEST_TRACK, KIT_TRACK] {
        let every = munges_by_tab(track);
        let last = every.last().and_then(|munges| munges.last()).expect("the munges stand in tabs");
        let typed = typed_of(last);
        let left = every.iter().map(|munges| holding(munges, &typed));
        let left: Vec<Vec<String>> = left.filter(|munges| !munges.is_empty()).collect();
        let mut reader = on_munges(track);
        type_text(&mut reader, &typed);
        for munges in &left {
            assert_eq!(reader.subwindow_rows(), *munges, "{track}: {typed}");
            reader.press(Key::Tab);
        }
        assert_eq!(reader.subwindow_rows(), left[0], "{track}: Tab goes round");
    }
}

/// The munges of a track's pattern, each tab's in the order of the tabs.
fn munges_by_tab(track: &str) -> Vec<Vec<String>> {
    let mut reader = on_munges(track);
    let titles = reader.subwindow().map(subwindow_tabs).unwrap_or_default().0;
    let mut every = Vec::new();
    for title in titles {
        assert!(reader.click_subwindow_tab(&title));
        every.push(reader.subwindow_rows());
    }
    every
}
