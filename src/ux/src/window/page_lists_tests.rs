// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's patterns on its Settings and a holder's More Generators as a person uses them: "+ Add" and Ctrl+N add, ENTER opens, `Bksp` takes
//! out, each undone as one step; and a double click on a field does what ENTER does there.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    MSG_EXISTING_PATTERN_CHOICE, MSG_NAME_LABEL, MSG_NEW_PATTERN_SOURCE_CHOICE, MSG_USER_TAB,
};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ADD_ROW, MSG_WINDOW_TRACK_CAPTION};

use crate::description::details::UiDetailsDescription;
use crate::description::list::UiRowTint;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{
    ADD_KEY, AFTER_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, TEST_SCENE, TEST_SET, TEST_TRACK,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// A name the tests' set has no pattern of.
const NEW_PATTERN: &str = "added tune";

/// The clip's Patterns the user found the fault with: one pattern named twice, another between and one after.
const REPEATING_LIST: [&str; 4] =
    [REPEATED_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, AFTER_PATTERN];
/// The places of that list's rows, counted from 0: the pattern between, and the second row of the repeated one.
const BETWEEN_ROW: usize = 1;
const REPEATED_AGAIN_ROW: usize = 2;

/// The rows of the page's list, the row that adds one left out.
fn listed(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.details().and_then(|page| page.list().cloned()).map(|list| list.rows);
    let rows = rows.unwrap_or_default().into_iter().filter(|row| !row.is_new_item);
    rows.map(|row| row.name().to_string()).collect()
}

/// Whether the row that adds to the page's list is gray.
fn is_add_gray(reader: &UiDescriptionReader) -> bool {
    let rows = reader.details().and_then(UiDetailsDescription::list).map(|list| &list.rows);
    let added = rows.into_iter().flatten().find(|row| row.is_new_item);
    added.expect("the list ends in the row that adds").tint == Some(UiRowTint::Unavailable)
}

fn undo(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
}

/// The reader on the tests' clip's page, which opens on the Settings that list its patterns.
fn on_clips_patterns() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    reader
}

/// "+ Add" on a clip's patterns asks where the pattern comes from; an existing one of its track's kind is listed
/// after the clip's own, and Undo takes it back; Ctrl+N asks the same, and a new one is named in a box.
#[test]
fn a_clips_add_row_and_ctrl_n_add_a_pattern_chosen_or_new() {
    let mut reader = on_clips_patterns();
    let before = listed(&reader);
    assert!(reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single));
    assert_eq!(
        reader.subwindow_rows(),
        [MSG_EXISTING_PATTERN_CHOICE, MSG_NEW_PATTERN_SOURCE_CHOICE]
    );
    assert!(reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE));
    let offered = reader.subwindow_rows();
    let chosen = offered.first().expect("the track's kind has patterns").clone();
    assert!(reader.click_subwindow_row(&chosen));
    assert_eq!(listed(&reader), [before.clone(), vec![chosen]].concat());
    undo(&mut reader);
    assert_eq!(listed(&reader), before);
    reader.press(ADD_KEY);
    assert!(reader.click_subwindow_row(MSG_NEW_PATTERN_SOURCE_CHOICE));
    assert!(reader.type_in_box(NEW_PATTERN), "a new pattern is named in a box");
    reader.press(Key::Enter);
    assert_eq!(listed(&reader).last().map(String::as_str), Some(NEW_PATTERN));
}

/// The places of the page's list's rows and their targets, the row that adds one left out, in the list's order.
fn row_places(reader: &UiDescriptionReader) -> Vec<(UiTargetId, Focus)> {
    let places = reader.page().map(UiPageDescription::places).unwrap_or_default();
    places.into_iter().filter(|(_, place)| matches!(place, Focus::Row(_))).collect()
}

/// The reader on the tests' clip's Patterns, the clip playing the list the user found the fault with (2026-12-19), its
/// own patterns taken out: each new name made in a box, a name already made chosen among the existing ones.
fn on_clip_repeating_a_pattern() -> UiDescriptionReader {
    let mut reader = on_clips_patterns();
    let own = listed(&reader);
    for name in REPEATING_LIST {
        let is_made = listed(&reader).iter().any(|each| each == name);
        reader.press(ADD_KEY);
        if is_made {
            assert!(reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE));
            assert!(reader.click_subwindow_row(name), "{name} is offered");
        } else {
            assert!(reader.click_subwindow_row(MSG_NEW_PATTERN_SOURCE_CHOICE));
            assert!(reader.type_in_box(name));
            reader.press(Key::Enter);
        }
    }
    for name in &own {
        assert!(reader.click(name, UiClickCount::Single));
        reader.press(Key::Backspace);
    }
    assert_eq!(listed(&reader), REPEATING_LIST);
    reader
}

/// On a clip's Patterns naming a pattern twice, Down from the first row reaches every row in turn, the second row of
/// the repeated pattern and those after it among them, each row a place of its own.
#[test]
fn down_reaches_every_row_of_a_clips_patterns_that_names_a_pattern_twice() {
    let mut reader = on_clip_repeating_a_pattern();
    let rows = row_places(&reader);
    let ((_, first), others) = rows.split_first().expect("the list has rows");
    assert_ne!(first, &rows[REPEATED_AGAIN_ROW].1, "each row is a place of its own");
    assert!(reader.click_place(first, UiClickCount::Single));
    for (target, _) in others {
        reader.press(Key::Down);
        assert_eq!(reader.page().and_then(UiPageDescription::cursor), Some(*target));
    }
}

/// `Bksp` on the second row of a pattern a clip names twice takes out that row, the first left.
#[test]
fn backspace_on_a_repeated_pattern_of_a_clip_takes_out_the_row_it_is_on() {
    let mut reader = on_clip_repeating_a_pattern();
    let repeated = row_places(&reader)[REPEATED_AGAIN_ROW].1.clone();
    assert!(reader.click_place(&repeated, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert_eq!(listed(&reader), [REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN]);
}

/// The second row of a pattern a clip names twice, dragged up onto the row before it, takes its place, the cursor on
/// the row moved.
#[test]
fn a_repeated_pattern_of_a_clip_dragged_moves_the_row_it_was_dragged_from() {
    let mut reader = on_clip_repeating_a_pattern();
    let rows = row_places(&reader);
    let (from, onto) = (&rows[REPEATED_AGAIN_ROW].1, &rows[BETWEEN_ROW].1);
    let letting_go = reader.carry_place(from, onto).expect("both rows are shown");
    reader.send(letting_go);
    let moved_up = [REPEATED_PATTERN, REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN];
    assert_eq!(listed(&reader), moved_up);
    let moved = row_places(&reader)[BETWEEN_ROW].0;
    assert_eq!(reader.page().and_then(UiPageDescription::cursor), Some(moved), "the cursor on it");
}

/// `Bksp` on a clip's pattern takes it out of the clip's list, but never its last.
#[test]
fn backspace_takes_a_pattern_out_of_a_clip_but_never_its_last() {
    let mut reader = on_clips_patterns();
    let before = listed(&reader);
    for name in &before {
        assert!(reader.click(name, UiClickCount::Single));
        reader.press(Key::Backspace);
    }
    assert_eq!(listed(&reader).len(), 1, "the clip keeps playing one pattern");
    assert!(reader.status().is_some_and(|status| status.is_refusal), "the last is refused");
}

/// On a track's More Generators, Ctrl+N adds one of the set's generators, ENTER on its row opens its page, and `Bksp`
/// takes it out of the list again.
#[test]
fn more_generators_adds_by_ctrl_n_opens_by_enter_and_takes_out_by_backspace() {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    assert!(reader.click(MSG_USER_TAB, UiClickCount::Single));
    let before = listed(&reader);
    reader.press(ADD_KEY);
    let offered = reader.subwindow_rows();
    let chosen = offered.first().expect("the set has a generator").clone();
    assert!(reader.click_subwindow_row(&chosen));
    let added = listed(&reader);
    assert_eq!(added.len(), before.len() + 1);
    let row = added.last().expect("a row was added").clone();
    reader.press(Key::Enter);
    let caption = reader.caption().unwrap_or_default();
    assert!(!caption.starts_with(MSG_WINDOW_TRACK_CAPTION), "ENTER opens the generator: {caption}");
    reader.press(Key::Escape);
    assert!(reader.click(&row, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert_eq!(listed(&reader), before);
}

/// On a track's, a scene's and a clip's More Generators of a set with no generators, "+ Add" is gray, and neither a
/// click on it, ENTER, Ctrl+N nor the legend adds, with no message; with a generator in the set it is not gray, and a
/// click on it asks which.
#[test]
fn add_on_more_generators_is_gray_in_a_set_with_no_generators() {
    let openings: Vec<fn(&mut UiDescriptionReader) -> bool> = vec![
        |reader| reader.click(TEST_TRACK, UiClickCount::Double),
        |reader| reader.click(TEST_SCENE, UiClickCount::Double),
        |reader| reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double),
    ];
    let offers_add = |reader: &UiDescriptionReader| {
        reader.legend_entries().iter().any(|(_, title)| *title == ActionTitle::ADD)
    };
    for open in openings {
        let mut reader = UiDescriptionReader::new();
        assert!(open(&mut reader) && reader.click(MSG_USER_TAB, UiClickCount::Single));
        assert!(is_add_gray(&reader), "the set has no generators");
        assert!(!offers_add(&reader), "{:?}", reader.legend_entries());
        assert!(reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single));
        for key in [Key::Enter, ADD_KEY] {
            assert!(!reader.is_subwindow_open(), "nothing asks for a generator");
            reader.press(key);
        }
        assert!(!reader.is_subwindow_open(), "nothing asks for a generator");
        assert!(reader.status().is_none_or(|status| status.text.is_empty()), "nothing is said");
        let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let window = UiWindow::new(SetSession::new(with_every_generator(document)));
        let mut reader = UiDescriptionReader::of(window);
        assert!(open(&mut reader) && reader.click(MSG_USER_TAB, UiClickCount::Single));
        assert!(!is_add_gray(&reader) && offers_add(&reader), "the set has generators");
        assert!(reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single));
        assert!(reader.is_subwindow_open(), "the generators are offered");
    }
}

/// A double click on a field that ENTER types into opens the box its value is typed in, as ENTER does.
#[test]
fn a_double_click_on_a_typed_field_opens_its_box_as_enter_does() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_NAME_LABEL, UiClickCount::Double));
    let is_box = |reader: &UiDescriptionReader| {
        matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { text_box: Some(_), .. }))
    };
    assert!(is_box(&reader), "the double click opens the box");
    reader.press(Key::Escape);
    reader.press(Key::Enter);
    assert!(is_box(&reader), "as ENTER does");
}
