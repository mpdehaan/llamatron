// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns as a person uses it: opened over a page and closed again, searched, gone along by the
//! arrows, listened to, and its groups made, renamed and filled.

use llamatron_model::commands::availability::Availability;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::PageName;
use llamatron_strings::text::errors::ERR_NAME_IN_USE;
use llamatron_strings::text::messages::{
    MSG_NEW_GROUP_PROMPT, MSG_RENAME_GROUP_PROMPT, MSG_RENAME_PATTERN_PROMPT,
};
use llamatron_strings::text::window::{
    ActionTitle, MSG_ADD_GROUP_ROW, MSG_ALL_PATTERNS, MSG_NEW_PATTERN_BUTTON,
    MSG_PATTERNS_BY_GROUP, MSG_PATTERNS_BY_TRACK, MSG_PATTERNS_NOT_USED,
    MSG_WINDOW_FILTER_PLACEHOLDER,
};
use llamatron_strings::{fill, named};

use super::context_bar::on_clip;
use super::deleting::{add_pattern, setlist};
use crate::testing::constants::{COPY_KEY, LISTEN_KEY, TEST_TRACK, UNDO_KEY};
use crate::testing::patterns::UiTilePart;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiOutsidePress, UiTilesRoom, UiUserInput};

/// The patterns of the tests' set's track of chords, which are also those of its group of chords; the rows after that
/// group's; the group added, and what a group and a pattern are renamed to.
mod test_names {
    pub(super) const CHORDS: [&str; 5] = ["pushes", "pushes-2", "stabs", "stabs-2", "stabs-3"];
    pub(super) const PUSHES: &str = "pushes";
    pub(super) const SECOND_PUSHES: &str = "pushes-2";
    pub(super) const STABS: &str = "stabs";
    pub(super) const GROUP: &str = "chords";
    pub(super) const OTHER_GROUP: &str = "drums";
    pub(super) const LAST_GROUP: &str = "lead";
    pub(super) const UNGROUPED: &str = "UNGROUPED";
    pub(super) const ADDED: &str = "fills";
    pub(super) const RENAMED: &str = "harmony";
}
use test_names::{
    ADDED, CHORDS, GROUP, LAST_GROUP, OTHER_GROUP, PUSHES, RENAMED, SECOND_PUSHES, STABS, UNGROUPED,
};

const RENAME_KEY: Key = Key::Character('n');
/// The text typed into the search, and how many patterns of the group of chords have it in their names.
const SEARCHED: &str = "STAB";
const FOUND: usize = 3;
/// How many columns of tiles the page says it has room for.
const COLUMNS: u16 = 2;

/// The window open on the group of chords, its tiles in two columns, the cursor on the first.
fn on_chords() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.open_patterns();
    reader.send(UiUserInput::TilesRoom(UiTilesRoom { columns: COLUMNS }));
    reader.click_pattern_row(GROUP, UiClickCount::Single);
    reader.arrow_to(Key::Right, PUSHES);
    reader
}

fn is_pattern_button_lit(reader: &UiDescriptionReader) -> bool {
    let buttons = reader.top_bar().into_iter().flat_map(|bar| &bar.list_buttons);
    let lit = buttons.filter(|button| button.availability == Availability::Active);
    lit.map(|button| button.title.as_str()).eq([PageName::PATTERNS])
}

/// Something a person does in the window: its words, and the clicks and keys.
type UiWindowAct = (&'static str, fn(&mut UiDescriptionReader));

#[test]
fn the_window_closes_to_the_page_as_it_was_and_another_window_replaces_it() {
    let closers: &[UiWindowAct] = &[
        ("its button", |reader| reader.click_mode(PageName::PATTERNS)),
        ("ESC", |reader| {
            reader.press(Key::Escape);
        }),
        ("the X", |reader| reader.click_dialog_x()),
        ("a click outside", |reader| {
            reader.send(UiUserInput::Outside(UiOutsidePress { button_action: None }));
        }),
    ];
    let place = |reader: &UiDescriptionReader| {
        let shown = reader.shown_place().map(|(kind, name)| (kind.to_string(), name.to_string()));
        (shown, reader.cursor(), reader.pattern_grid().cursor())
    };
    for (name, close) in closers {
        let mut reader = on_clip();
        reader.press(Key::Right);
        let before = place(&reader);
        reader.open_patterns();
        assert_eq!(reader.subwindow_title(), Some(PageName::PATTERNS));
        assert!(is_pattern_button_lit(&reader), "its button is lit while it is open");
        assert_eq!(reader.tile_under_cursor(), Some(STABS), "the cursor is on the page's pattern");
        reader.press(Key::Down);
        close(&mut reader);
        assert!(!reader.is_subwindow_open(), "{name} closes it");
        assert_eq!(place(&reader), before, "{name}");
    }
    let mut reader = on_clip();
    reader.open_patterns();
    reader.click_titled(KeyRegion::TopBar, PageName::SONGS);
    assert_eq!(reader.subwindow_title(), Some(PageName::SONGS));
}

#[test]
fn a_search_narrows_the_tiles_of_every_group_and_counts_what_it_finds_in_each() {
    let mut reader = on_chords();
    assert_eq!(reader.tiles(), CHORDS);
    reader.type_in_box(SEARCHED);
    assert_eq!(reader.tiles(), [STABS, "stabs-2", "stabs-3"]);
    let counts = reader.pattern_row_counts();
    let count = |title: &str| {
        let (_, count) = counts.iter().find(|(row, _)| row == title)?;
        count.parse::<usize>().ok()
    };
    assert_eq!(count(GROUP), Some(FOUND));
    assert_eq!(count(OTHER_GROUP), Some(0));
    reader.press(Key::Enter);
    assert_eq!(reader.tile_under_cursor(), Some(STABS), "ENTER goes to the first one found");
    assert_eq!(reader.pattern_uses(), Some("Used in 1 clip in intro"));
}

#[test]
fn by_track_lists_the_patterns_that_the_clips_of_each_track_play() {
    let mut reader = UiDescriptionReader::new();
    reader.open_patterns();
    reader.click_patterns_view(MSG_PATTERNS_BY_TRACK);
    reader.click_pattern_row(TEST_TRACK, UiClickCount::Single);
    assert_eq!(reader.tiles(), CHORDS);
    reader.click_pattern_row(MSG_PATTERNS_NOT_USED, UiClickCount::Single);
    assert!(reader.tiles().is_empty());
    reader.press(Key::Escape);
    reader.open_patterns();
    assert!(reader.subwindow_rows().iter().any(|row| row == TEST_TRACK), "the view last used");
}

#[test]
fn the_arrows_reach_every_part_of_the_window() {
    let mut reader = on_chords();
    reader.arrow_to(Key::Right, SECOND_PUSHES);
    reader.arrow_at_edge(Key::Right);
    reader.arrow_to(Key::Down, "stabs-2");
    reader.arrow_to(Key::Down, MSG_NEW_PATTERN_BUTTON);
    reader.arrow_to(Key::Up, "stabs-2");
    reader.arrow_to(Key::Left, STABS);
    reader.arrow_to(Key::Up, PUSHES);
    reader.arrow_to(Key::Up, MSG_WINDOW_FILTER_PLACEHOLDER);
    reader.arrow_to(Key::Down, PUSHES);
    reader.arrow_to(Key::Left, GROUP);
    for group in [OTHER_GROUP, LAST_GROUP, UNGROUPED, MSG_ADD_GROUP_ROW] {
        reader.arrow_to(Key::Down, group);
    }
    reader.click_pattern_row(MSG_ALL_PATTERNS, UiClickCount::Single);
    reader.arrow_to(Key::Up, MSG_PATTERNS_BY_GROUP);
    reader.arrow_to(Key::Right, MSG_PATTERNS_BY_TRACK);
    reader.arrow_to(Key::Down, MSG_ALL_PATTERNS);
}

/// The cursor moved onto another pattern plays it only while one plays, and closing the window stops what it played.
#[test]
fn a_pattern_plays_by_its_play_button_or_l_and_the_cursor_moves_on_to_the_next() {
    let mut reader = on_chords();
    reader.press(Key::Right);
    assert!(!reader.window().is_playing(), "a move while nothing plays plays nothing");
    reader.press(LISTEN_KEY);
    assert_eq!(reader.playing_tile(), Some(SECOND_PUSHES), "L");
    reader.press(Key::Left);
    assert_eq!(reader.playing_tile(), Some(PUSHES), "the cursor moved while one plays");
    reader.click_tile(PUSHES, UiTilePart::PlayButton, UiClickCount::Single);
    assert!(!reader.window().is_playing(), "its button stops the one that plays");
    reader.click_tile(STABS, UiTilePart::PlayButton, UiClickCount::Single);
    assert_eq!(reader.playing_tile(), Some(STABS), "a click on a play button");
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert!(!reader.window().is_playing(), "Stop");
    reader.press(LISTEN_KEY);
    reader.press(Key::Escape);
    assert!(!reader.window().is_playing(), "the window closed");
}

/// The box asked for by something a person does, a name typed into it, and the change then undone.
fn rename((how, ask): UiWindowAct, title: &str, has_name: fn(&Setlist) -> bool) {
    let mut reader = on_chords();
    let before = setlist(&reader).clone();
    ask(&mut reader);
    assert_eq!(reader.subwindow_title(), Some(title), "{how}");
    reader.type_in_box(RENAMED);
    reader.press(Key::Enter);
    assert!(has_name(setlist(&reader)), "{how}");
    assert_eq!(reader.subwindow_title(), Some(PageName::PATTERNS), "the window stays");
    let shown = [reader.tiles(), reader.subwindow_rows()].concat();
    assert!(shown.iter().any(|name| name == RENAMED), "{how}: {shown:?}");
    reader.press(UNDO_KEY);
    assert_eq!(*setlist(&reader), before, "{how}: one undo");
}

#[test]
fn n_and_a_double_click_on_a_name_rename_a_pattern_and_a_group() {
    let of_pattern: &[UiWindowAct] = &[
        ("N on a tile", |reader| {
            reader.press(RENAME_KEY);
        }),
        ("a double click on a tile's name", |reader| {
            reader.click_tile(PUSHES, UiTilePart::Name, UiClickCount::Double);
        }),
    ];
    let of_group: &[UiWindowAct] = &[
        ("N on a group's row", |reader| {
            reader.click_pattern_row(GROUP, UiClickCount::Single);
            reader.press(RENAME_KEY);
        }),
        ("ENTER on a group's row", |reader| {
            reader.click_pattern_row(GROUP, UiClickCount::Single);
            reader.press(Key::Enter);
        }),
        ("a double click on a group's row", |reader| {
            reader.click_pattern_row(GROUP, UiClickCount::Double);
        }),
    ];
    let asked = |prompt: &str, name: &str| named(prompt, &[(fill::NAME, name.into())]);
    for act in of_pattern {
        let title = asked(MSG_RENAME_PATTERN_PROMPT, PUSHES);
        rename(*act, &title, |set| set.pattern(RENAMED).is_some());
    }
    for act in of_group {
        let title = asked(MSG_RENAME_GROUP_PROMPT, GROUP);
        rename(*act, &title, |set| set.pattern_groups().iter().any(|group| group == RENAMED));
    }
    let mut reader = on_chords();
    reader.click_pattern_row(MSG_ALL_PATTERNS, UiClickCount::Double);
    assert_eq!(reader.subwindow_title(), Some(PageName::PATTERNS), "no group to rename");
}

/// Add a group by the row under the list.
fn add_group(reader: &mut UiDescriptionReader, name: &str) {
    reader.click_pattern_row(MSG_ALL_PATTERNS, UiClickCount::Single);
    reader.click_add_group();
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_GROUP_PROMPT), "the new group's name asked");
    reader.type_in_box(name);
    reader.press(Key::Enter);
}

/// A group added is empty and chosen, so a pattern added next is in it; a pattern dragged onto its row joins it, and one
/// added while every pattern shows is in no group.
#[test]
fn a_group_is_added_empty_and_filled_by_new_patterns_and_by_a_drag() {
    let mut reader = on_chords();
    let before = setlist(&reader).clone();
    add_group(&mut reader, ADDED);
    assert!(setlist(&reader).pattern_groups().iter().any(|group| group == ADDED));
    assert!(reader.tiles().is_empty(), "the new group is chosen, and is empty");
    reader.press(UNDO_KEY);
    assert_eq!(*setlist(&reader), before, "one undo takes the group away");

    add_group(&mut reader, ADDED);
    let [in_group, in_none] = ["spare a", "spare b"];
    add_pattern(&mut reader, in_group);
    assert_eq!(reader.tile_under_cursor(), Some(in_group), "the cursor is on the new pattern");
    reader.click_pattern_row(MSG_ALL_PATTERNS, UiClickCount::Single);
    add_pattern(&mut reader, in_none);
    reader.drag_tile_onto(PUSHES, ADDED);
    let set = setlist(&reader);
    assert_eq!(set.patterns_in(Some(ADDED)), [PUSHES, in_group]);
    assert_eq!(set.pattern_group(in_none), Some(ListGroupKind::Ungrouped));
}

#[test]
fn add_group_refuses_a_name_another_group_has() {
    let mut reader = on_chords();
    let before = setlist(&reader).clone();
    let taken = GROUP.to_uppercase();
    add_group(&mut reader, &taken);
    let said = named(ERR_NAME_IN_USE, &[(fill::NAME, taken.as_str().into())]);
    let status = reader.status().cloned();
    assert!(status.as_ref().is_some_and(|status| status.is_refusal), "{status:?}");
    assert_eq!(status.map(|status| status.text), Some(said));
    assert_eq!(*setlist(&reader), before, "nothing added");
}

#[test]
fn copy_copies_the_pattern_under_the_cursor_and_nothing_on_a_row() {
    let mut reader = on_chords();
    reader.press(COPY_KEY);
    assert_eq!(reader.tiles().len(), CHORDS.len() + 1, "the copy is in the same group");
    let copy = reader.tile_under_cursor().map(str::to_string).expect("the cursor is on the copy");
    assert!(!CHORDS.contains(&copy.as_str()), "{copy}");
    reader.click_pattern_row(GROUP, UiClickCount::Single);
    let before = setlist(&reader).clone();
    reader.press(COPY_KEY);
    assert_eq!(*setlist(&reader), before, "nothing is copied on a group's row");
}
