// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's Patterns and a holder's More Generators as a person uses them: "+ Add" and A add, ENTER opens, `Bksp` takes
//! out, each undone as one step; and a double click on a field does what ENTER does there.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    MSG_EXISTING_PATTERN_CHOICE, MSG_NAME_LABEL, MSG_NEW_PATTERN_SOURCE_CHOICE, MSG_PATTERNS_LABEL,
    MSG_USER_TAB,
};
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;

use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{TEST_SCENE, TEST_SET, TEST_TRACK};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// The keys this file presses, each by what it does here.
const ADD_KEY: Key = Key::Character('a');

/// A name the tests' set has no pattern of.
const NEW_PATTERN: &str = "added tune";

/// The rows of the page's list, the row that adds one left out.
fn listed(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.details().and_then(|page| page.list.as_ref()).map(|list| list.rows.clone());
    let rows = rows.unwrap_or_default().into_iter().filter(|row| !row.is_new_item);
    rows.map(|row| row.name().to_string()).collect()
}

fn undo(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
}

/// The reader on the tests' clip's page, its Patterns tab shown.
fn on_clips_patterns() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_PATTERNS_LABEL, UiClickCount::Single));
    reader
}

/// "+ Add" on a clip's patterns asks where the pattern comes from; an existing one of its track's kind is listed
/// after the clip's own, and Undo takes it back; A asks the same, and a new one is named in a box.
#[test]
fn a_clips_add_row_and_a_add_a_pattern_chosen_or_new() {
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

/// On a track's More Generators, A adds one of the set's generators, ENTER on its row opens its page, and `Bksp`
/// takes it out of the list again.
#[test]
fn more_generators_adds_by_a_opens_by_enter_and_takes_out_by_backspace() {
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
    let caption = reader.details().map(|page| page.stripe.caption.clone()).unwrap_or_default();
    assert!(
        !caption.contains(TEST_TRACK.to_uppercase().as_str()),
        "ENTER opens the generator: {caption}"
    );
    reader.press(Key::Escape);
    assert!(reader.click(&row, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert_eq!(listed(&reader), before);
}

/// A double click on a field that ENTER types into opens the box its value is typed in, as ENTER does.
#[test]
fn a_double_click_on_a_typed_field_opens_its_box_as_enter_does() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_NAME_LABEL, UiClickCount::Single));
    assert!(reader.click(MSG_NAME_LABEL, UiClickCount::Double));
    let is_box = |reader: &UiDescriptionReader| {
        matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { text_box: Some(_), .. }))
    };
    assert!(is_box(&reader), "the double click opens the box");
    reader.press(Key::Escape);
    reader.press(Key::Enter);
    assert!(is_box(&reader), "as ENTER does");
}
