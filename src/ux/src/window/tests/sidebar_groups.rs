// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person folds and opens the groups of the sidebar's Patterns list under their headings (LCD.8): ENTER or a
//! click on a heading, the cursor standing on the heading as on a row, which nothing copies.

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::shown::{section_heading, SectionState};

use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiRegionClick, UiUserInput};

/// A group of the tests' set's patterns, and its first pattern by name.
mod test_names {
    pub(super) const GROUP: &str = "chords";
    pub(super) const FIRST_OF_GROUP: &str = "pushes";
}
use test_names::{FIRST_OF_GROUP, GROUP};
/// The most rows Up passes on its way to a heading.
const MOST_ROWS: usize = 100;
/// The list's key that copies the row under its cursor.
const COPY_KEY: Key = Key::Character('c');

/// The place of the group's heading in the sidebar's list.
fn heading_place() -> Focus {
    Focus::Group(ListGroupKind::Named(GROUP.to_string()))
}

/// The Patterns list shown, the sidebar's cursor on the group's first pattern by a click, then Up until it is on the
/// group's heading.
fn reader_on_heading() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(FIRST_OF_GROUP, UiClickCount::Single));
    for _ in 0..MOST_ROWS {
        if reader.sidebar_cursor() == Some(heading_place()) {
            break;
        }
        reader.press(Key::Up);
    }
    reader
}

/// The foot's Copy button as shown.
fn foots_copy(reader: &UiDescriptionReader) -> Option<Availability> {
    let buttons = &reader.sidebar()?.buttons;
    buttons.iter().find(|button| button.action == Command::Copy).map(|button| button.availability)
}

/// The foot's Copy is lit on a pattern's row and dimmed on a group's heading, which cannot be copied; C there copies
/// nothing.
#[test]
fn the_foots_copy_is_lit_on_a_patterns_row_and_dimmed_on_a_groups_heading() {
    let mut on_row = UiDescriptionReader::new();
    assert!(on_row.click_mode("Patterns"));
    assert!(on_row.click(FIRST_OF_GROUP, UiClickCount::Single));
    assert_eq!(foots_copy(&on_row), Some(Availability::Enabled), "lit on a pattern");
    let mut reader = reader_on_heading();
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()));
    assert_eq!(foots_copy(&reader), Some(Availability::Disabled), "dimmed on a heading");
    let rows = reader.sidebar_rows();
    reader.press(COPY_KEY);
    assert_eq!(reader.sidebar_rows(), rows, "C on a heading copies nothing");
}

/// Whether the foot shows a button.
fn foot_shows(reader: &UiDescriptionReader, command: Command) -> bool {
    reader
        .sidebar()
        .is_some_and(|sidebar| sidebar.buttons.iter().any(|button| button.action == command))
}

/// The foot's buttons belong to the sidebar's list: with the keys given to the page of the pattern last shown, which
/// could be copied and deleted there, the foot's Copy stays dimmed and its Delete hidden while the list's cursor is on a
/// group's heading; on a pattern's row both are lit, the keys still on the page.
#[test]
fn the_foots_copy_and_delete_follow_the_lists_row_wherever_the_keys_are() {
    let to_page = UiUserInput::Region(UiRegionClick { region: KeyRegion::Page });
    let mut reader = reader_on_heading();
    reader.send(to_page.clone());
    assert_eq!(
        reader.window().session.navigation.region(),
        KeyRegion::Page,
        "the keys on the page"
    );
    assert_eq!(foots_copy(&reader), Some(Availability::Disabled), "dimmed on a heading");
    assert!(!foot_shows(&reader, Command::Delete), "no Delete on a heading");
    let mut on_row = UiDescriptionReader::new();
    assert!(on_row.click_mode("Patterns"));
    assert!(on_row.click(FIRST_OF_GROUP, UiClickCount::Single));
    on_row.send(to_page);
    assert_eq!(foots_copy(&on_row), Some(Availability::Enabled), "lit on a pattern");
    assert!(foot_shows(&on_row, Command::Delete), "Delete on a pattern");
}

#[test]
fn every_pattern_of_a_group_stands_under_its_open_heading_and_the_cursor_stops_on_the_heading() {
    let reader = reader_on_heading();
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()), "Up stops on the heading");
    let rows = reader.sidebar_rows();
    let heading = rows.iter().position(|row| *row == section_heading(GROUP, SectionState::Open));
    let first = rows.iter().position(|row| row == FIRST_OF_GROUP);
    assert!(heading.is_some_and(|heading| first == Some(heading + 1)), "{rows:?}");
}

#[test]
fn enter_on_a_groups_heading_folds_its_patterns_and_enter_again_shows_them() {
    let mut reader = reader_on_heading();
    reader.press(Key::Enter);
    let rows = reader.sidebar_rows();
    assert!(rows.contains(&section_heading(GROUP, SectionState::Closed)), "{rows:?}");
    assert!(!rows.iter().any(|row| row == FIRST_OF_GROUP), "folded: {rows:?}");
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()), "the cursor stays on the heading");
    reader.press(Key::Enter);
    let rows = reader.sidebar_rows();
    assert!(rows.contains(&section_heading(GROUP, SectionState::Open)), "{rows:?}");
    assert!(rows.iter().any(|row| row == FIRST_OF_GROUP), "open again: {rows:?}");
}

#[test]
fn a_click_on_a_groups_heading_folds_its_patterns_and_a_second_click_shows_them() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(&section_heading(GROUP, SectionState::Open), UiClickCount::Single));
    let rows = reader.sidebar_rows();
    assert!(!rows.iter().any(|row| row == FIRST_OF_GROUP), "folded: {rows:?}");
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()), "the cursor goes to the heading");
    assert!(reader.click(&section_heading(GROUP, SectionState::Closed), UiClickCount::Single));
    let rows = reader.sidebar_rows();
    assert!(rows.iter().any(|row| row == FIRST_OF_GROUP), "open again: {rows:?}");
}

#[test]
fn a_search_shows_a_folded_groups_matching_patterns_under_its_open_heading() {
    let mut reader = reader_on_heading();
    reader.press(Key::Enter);
    assert!(reader.type_in_filter(FIRST_OF_GROUP));
    let rows = reader.sidebar_rows();
    let heading = rows.iter().position(|row| *row == section_heading(GROUP, SectionState::Open));
    let first = rows.iter().position(|row| row == FIRST_OF_GROUP);
    assert!(heading.is_some_and(|heading| first == Some(heading + 1)), "{rows:?}");
}

#[test]
fn a_cleared_search_folds_a_folded_group_again() {
    let mut reader = reader_on_heading();
    reader.press(Key::Enter);
    assert!(reader.type_in_filter(FIRST_OF_GROUP));
    let cleared = "";
    assert!(reader.type_in_filter(cleared));
    let rows = reader.sidebar_rows();
    assert!(rows.contains(&section_heading(GROUP, SectionState::Closed)), "{rows:?}");
    assert!(!rows.iter().any(|row| row == FIRST_OF_GROUP), "folded again: {rows:?}");
}

#[test]
fn a_group_chosen_in_the_group_filter_shows_its_patterns_with_no_heading() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click_group());
    assert!(reader.click_subwindow_row(GROUP));
    let has_heading = |reader: &UiDescriptionReader| {
        let mut rows = reader.sidebar().into_iter().flat_map(|sidebar| &sidebar.list.rows);
        rows.any(|row| row.group.is_some())
    };
    assert!(!has_heading(&reader), "{:?}", reader.sidebar_rows());
    assert_eq!(reader.sidebar_rows().first().map(String::as_str), Some(FIRST_OF_GROUP));
}
