// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person meets the groups of the sidebar's Patterns list under their headings (LCD.8): each of the set's groups
//! headed, the search box alone above the list; ENTER or a click on a heading's mark folding and opening it, the
//! cursor standing on the heading as on a row, which nothing copies, N renames and Bksp deletes with its patterns.

use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs::GRID;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::shown::{section_heading, SectionState};
use llamatron_strings::text::messages::MSG_RENAME_GROUP_PROMPT;
use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;
use llamatron_strings::{fill, named};

use crate::looks::lists::{describe_sidebar, place_cursors};
use crate::testing::constants::{ADD_KEY, COPY_ITEM_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiRegionClick, UiUserInput};

/// A group of the tests' set's patterns, its first pattern by name, and the group's new name once renamed.
mod test_names {
    pub(super) const GROUP: &str = "chords";
    pub(super) const FIRST_OF_GROUP: &str = "pushes";
    pub(super) const RENAMED: &str = "harmony";
    /// The group's heading open and folded, and the first section's of a pattern's Grid.
    pub(super) const OPEN_GROUP: &str = "▾ chords";
    pub(super) const FOLDED_GROUP: &str = "▸ chords";
    pub(super) const OPEN_SECTION: &str = "▾ Basics";
    pub(super) const FOLDED_SECTION: &str = "▸ Basics";
}
use test_names::{
    FIRST_OF_GROUP, FOLDED_GROUP, FOLDED_SECTION, GROUP, OPEN_GROUP, OPEN_SECTION, RENAMED,
};
/// The most rows Up passes on its way to a heading.
const MOST_ROWS: usize = 100;
/// The list's key that renames the row under its cursor.
const RENAME_KEY: Key = Key::Character('n');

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
    reader.button(KeyRegion::Foot, Command::Copy).map(|button| button.availability)
}

/// The foot's Copy is lit on a pattern's row and dimmed on a group's heading, which cannot be copied; Ctrl+C there copies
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
    reader.press(COPY_ITEM_KEY);
    assert_eq!(reader.sidebar_rows(), rows, "Ctrl+C on a heading copies nothing");
}

/// Whether the foot shows a button.
fn foot_shows(reader: &UiDescriptionReader, command: Command) -> bool {
    reader.button(KeyRegion::Foot, command).is_some()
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

/// Every heading that folds starts with an arrow: down while it is open, right while it is folded. The headings of the
/// sidebar's groups and of the sections of a pattern's Grid do.
#[test]
fn a_heading_that_folds_has_a_down_arrow_open_and_a_right_arrow_folded() {
    let mut reader = reader_on_heading();
    let group = |reader: &UiDescriptionReader| {
        let rows = reader.sidebar_rows();
        rows.into_iter().find(|row| row.ends_with(GROUP)).expect("the group has its heading")
    };
    assert_eq!(group(&reader), OPEN_GROUP);
    reader.press(Key::Enter);
    assert_eq!(group(&reader), FOLDED_GROUP);
    reader.press(Key::Enter);
    assert!(reader.click(FIRST_OF_GROUP, UiClickCount::Double), "the pattern opens");
    assert!(reader.click(GRID.label().as_str(), UiClickCount::Single), "its Grid shows");
    let section = |reader: &UiDescriptionReader| {
        let shown = reader.details().and_then(|page| page.sections.first());
        shown.map(|section| section.title.clone()).expect("the Grid has sections")
    };
    assert_eq!(section(&reader), OPEN_SECTION);
    assert!(reader.click(RowSection::Basics.shown_name(), UiClickCount::Single));
    assert_eq!(section(&reader), FOLDED_SECTION);
}

/// A click on a group's heading's mark folds its patterns, the cursor going to the heading, and a second click there
/// shows them (3438 A).
#[test]
fn a_click_on_a_groups_mark_folds_its_patterns_and_a_second_click_shows_them() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let open = section_heading(GROUP, SectionState::Open);
    assert!(reader.click_group_mark(&open, UiClickCount::Single));
    let rows = reader.sidebar_rows();
    assert!(!rows.iter().any(|row| row == FIRST_OF_GROUP), "folded: {rows:?}");
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()), "the cursor goes to the heading");
    let folded = section_heading(GROUP, SectionState::Closed);
    assert!(reader.click_group_mark(&folded, UiClickCount::Single));
    let rows = reader.sidebar_rows();
    assert!(rows.iter().any(|row| row == FIRST_OF_GROUP), "open again: {rows:?}");
}

/// A click on a group's heading's name puts the cursor on the heading and folds nothing (3438 A).
#[test]
fn a_click_on_a_groups_name_puts_the_cursor_there_and_folds_nothing() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(&section_heading(GROUP, SectionState::Open), UiClickCount::Single));
    assert_eq!(reader.sidebar_cursor(), Some(heading_place()), "the cursor goes to the heading");
    let rows = reader.sidebar_rows();
    assert!(rows.iter().any(|row| row == FIRST_OF_GROUP), "still open: {rows:?}");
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

/// The Patterns list as the window opens heads each of the set's named groups, open, in the order of their names, then
/// the patterns in no group where the set has any.
#[test]
fn the_patterns_list_heads_each_of_the_sets_groups_as_the_window_opens() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let setlist = reader.window().session.document.setlist();
    let mut titles = setlist.pattern_groups();
    if !setlist.patterns_in(None).is_empty() {
        titles.push(MSG_WINDOW_UNGROUPED.to_string());
    }
    let expected: Vec<String> =
        titles.iter().map(|title| section_heading(title, SectionState::Open)).collect();
    let headings: Vec<String> = reader
        .sidebar()
        .into_iter()
        .flat_map(|sidebar| sidebar.list.rows.iter())
        .filter(|row| row.group.is_some())
        .map(|row| row.name().to_string())
        .collect();
    assert!(!headings.is_empty(), "the tests' set has groups");
    assert_eq!(headings, expected);
}

/// The search box stands alone above the list: Up from the list's top reaches the search box, and Up from it the mode
/// keys, nothing between them.
#[test]
fn up_from_the_lists_top_reaches_the_search_box_then_the_mode_keys() {
    let mut reader = reader_on_heading();
    for _ in 0..MOST_ROWS {
        if reader.window().session.navigation.region() != KeyRegion::List {
            break;
        }
        reader.press(Key::Up);
    }
    assert_eq!(reader.window().session.navigation.region(), KeyRegion::Filter);
    reader.press(Key::Up);
    assert_eq!(reader.window().session.navigation.region(), KeyRegion::Modes);
}

/// N on a group's heading asks the group's new name, its own first; the name typed renames the group, its patterns
/// under the heading of the new name with the cursor on it; one Undo gives the group its old name back.
#[test]
fn n_on_a_groups_heading_renames_the_group_as_one_undo_step() {
    let mut reader = reader_on_heading();
    reader.press(RENAME_KEY);
    let asked = named(MSG_RENAME_GROUP_PROMPT, &[(fill::NAME, GROUP.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()));
    assert!(reader.type_in_box(RENAMED));
    reader.press(Key::Enter);
    let groups =
        |reader: &UiDescriptionReader| reader.window().session.document.setlist().pattern_groups();
    assert!(groups(&reader).iter().any(|group| group == RENAMED), "{:?}", groups(&reader));
    assert!(!groups(&reader).iter().any(|group| group == GROUP));
    let renamed = Focus::Group(ListGroupKind::Named(RENAMED.to_string()));
    assert_eq!(reader.sidebar_cursor(), Some(renamed), "the cursor on the renamed heading");
    let rows = reader.sidebar_rows();
    let heading = rows.iter().position(|row| *row == section_heading(RENAMED, SectionState::Open));
    let first = rows.iter().position(|row| row == FIRST_OF_GROUP);
    assert!(heading.is_some_and(|heading| first == Some(heading + 1)), "{rows:?}");
    reader.press(UNDO_KEY);
    assert!(groups(&reader).iter().any(|group| group == GROUP), "{:?}", groups(&reader));
    assert!(!groups(&reader).iter().any(|group| group == RENAMED));
}

/// A double click on a group's heading's name asks the group's new name, as N does, its first click folding nothing
/// (3438 A).
#[test]
fn a_double_click_on_a_groups_heading_asks_its_new_name() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let heading = section_heading(GROUP, SectionState::Open);
    assert!(reader.click(&heading, UiClickCount::Double), "the first click folds nothing");
    let asked = named(MSG_RENAME_GROUP_PROMPT, &[(fill::NAME, GROUP.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()));
}

/// N on the heading of the patterns in no group, a pattern added there by Ctrl+N, renames nothing and asks nothing.
#[test]
fn n_on_the_heading_of_the_patterns_in_no_group_asks_nothing() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(FIRST_OF_GROUP, UiClickCount::Single));
    reader.press(ADD_KEY);
    reader.press(Key::Enter);
    let ungrouped = section_heading(MSG_WINDOW_UNGROUPED, SectionState::Open);
    assert!(reader.click(&ungrouped, UiClickCount::Single), "{:?}", reader.sidebar_rows());
    assert_eq!(reader.sidebar_cursor(), Some(Focus::Group(ListGroupKind::Ungrouped)));
    let groups = reader.window().session.document.setlist().pattern_groups();
    reader.press(RENAME_KEY);
    assert_eq!(reader.subwindow_title(), None, "nothing asked");
    assert_eq!(reader.window().session.document.setlist().pattern_groups(), groups);
}

/// The sidebar the page shows is the set's as it stands, as if it were described anew.
fn assert_sidebar_is_current(reader: &UiDescriptionReader, after: &str) {
    let window = reader.window();
    let state = window.session.navigation.sidebar();
    let mut anew = describe_sidebar(&window.session.document, state);
    place_cursors(&mut anew, state);
    let shown = reader.sidebar().expect("the sidebar");
    assert_eq!(shown.list.rows, anew.list.rows, "{after}: the rows");
    assert_eq!(shown.modes, anew.modes, "{after}: the modes");
}

/// The sidebar's list is described again only where the set or the sidebar changed, and is never out of date: after its
/// cursor moves, a group folds and opens, a search is typed and cleared, a group is renamed, a pattern is copied,
/// renamed and taken away, each change is undone, and another mode is chosen and left, it shows what the set holds.
#[test]
fn the_sidebars_list_is_current_after_every_change_of_the_set_or_the_sidebar() {
    let mut reader = reader_on_heading();
    let keys = [
        (Key::Down, "the cursor down"),
        (Key::Up, "the cursor up"),
        (Key::Enter, "the group folded"),
        (Key::Enter, "the group open"),
        (RENAME_KEY, "a new name asked"),
    ];
    for (key, after) in keys {
        reader.press(key);
        assert_sidebar_is_current(&reader, after);
    }
    let named_in = |reader: &UiDescriptionReader, name: &str| {
        reader.sidebar_rows().iter().any(|row| row.contains(name))
    };
    assert!(reader.type_in_box(RENAMED));
    reader.press(Key::Enter);
    assert!(named_in(&reader, RENAMED), "the group's new name shows");
    assert_sidebar_is_current(&reader, "the group renamed");
    reader.press(UNDO_KEY);
    assert!(!named_in(&reader, RENAMED), "its old name shows");
    assert_sidebar_is_current(&reader, "the new name undone");
    for text in [FIRST_OF_GROUP, ""] {
        assert!(reader.type_in_filter(text));
        assert_sidebar_is_current(&reader, "a search");
    }
    assert!(reader.click(FIRST_OF_GROUP, UiClickCount::Single));
    assert_sidebar_is_current(&reader, "a pattern clicked");
    let rows = reader.sidebar_rows().len();
    reader.press(COPY_ITEM_KEY);
    assert_eq!(reader.sidebar_rows().len(), rows + 1, "the copy shows");
    assert_sidebar_is_current(&reader, "a pattern copied");
    reader.press(UNDO_KEY);
    assert_eq!(reader.sidebar_rows().len(), rows, "the copy is gone");
    assert_sidebar_is_current(&reader, "the copy undone");
    for mode in ["Scales", "Patterns"] {
        assert!(reader.click_mode(mode));
        assert_sidebar_is_current(&reader, mode);
    }
}
