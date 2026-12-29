// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pickers searched by typing, as a person types: the list narrows to the choices whose names hold what is typed, Bksp
//! takes the last letter away, and ENTER chooses the row the cursor is on.

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::pattern_groups::BlankPattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{PageName, MSG_GROOVE_LABEL};
use llamatron_strings::text::window::MSG_WINDOW_FILTER_PLACEHOLDER;

use super::ARRANGE_KEY;
use crate::testing::constants::{
    COPY_ITEM_KEY, JUMP_KEY, KIT_TRACK, MANIPULATE_KEY, NO_CHOICE, TEST_SCENE, TEST_TRACK,
};
use crate::testing::{subwindow_tabs, UiDescriptionReader};
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// How many letters of a choice's name a test types.
const TYPED_LETTERS: usize = 3;
/// The most choices a list has that is not searched.
const MOST_NOT_SEARCHED: usize = 9;
/// The word the patterns a test adds are named from, which no other has, and their steps.
const ADDED_PATTERN: &str = "q-z";
const ADDED_STEPS: i64 = 16;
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

/// The names among some that hold a text, whatever their letters' case.
fn holding(names: &[String], text: &str) -> Vec<String> {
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

/// The patterns to choose from for an empty cell, open, in a set with patterns added until the list has so many rows.
fn on_patterns_listed(count: usize) -> UiDescriptionReader {
    let mut started = UiDescriptionReader::new();
    assert!(started.click_place(&Focus::AddScene, UiClickCount::Single), "a scene is added");
    let scene = started.scene_names().last().cloned().expect("the scene added");
    let mut set = started.window().session.document.setlist().clone();
    for number in 0..=count {
        let session = SetSession::new(Document::new(set.clone(), None));
        let mut reader = UiDescriptionReader::of(UiWindow::new(session));
        assert!(reader.click_cell(KIT_TRACK, &scene, UiClickCount::Single));
        reader.press(Key::Enter);
        if reader.subwindow_rows().len() == count {
            return reader;
        }
        let name = format!("{ADDED_PATTERN} {number}");
        let kind = TrackType::Kit;
        let blank = BlankPattern { name: &name, steps: ADDED_STEPS, group: None, kind };
        set.add_blank_pattern(&blank).expect("the pattern is added");
    }
    panic!("a list of {count} patterns")
}

/// A list of nine choices shows no line to search on, and a letter typed there changes nothing.
#[test]
fn typing_in_a_list_of_nine_choices_searches_nothing() {
    let mut reader = on_patterns_listed(MOST_NOT_SEARCHED);
    let rows = reader.subwindow_rows();
    assert!(reader.search_line().is_none());
    let cursor = reader.list_cursor();
    type_text(&mut reader, NO_CHOICE);
    assert_eq!((reader.subwindow_rows(), reader.list_cursor()), (rows, cursor));
    assert!(reader.is_subwindow_open(), "the letters close nothing");
}

/// A list of ten choices shows the line to search on, still shown once the list is narrowed to fewer.
#[test]
fn typing_in_a_list_of_ten_choices_narrows_it() {
    let mut reader = on_patterns_listed(MOST_NOT_SEARCHED + 1);
    let rows = reader.subwindow_rows();
    assert_eq!(search_shown(&reader), (String::new(), rows.len()));
    let left = holding(&rows, ADDED_PATTERN);
    assert!(!left.is_empty() && left.len() < rows.len(), "{rows:?}");
    type_text(&mut reader, ADDED_PATTERN);
    assert_eq!(reader.subwindow_rows(), left);
    assert_eq!(search_shown(&reader), (ADDED_PATTERN.to_string(), rows.len()));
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
        let left = every.iter().map(|manipulations| holding(manipulations, &typed));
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
