// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of a clip's patterns as a person uses it: adding, choosing, renaming, repeating and taking out a pattern, each
//! change undone as one step.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::{
    MSG_COUNT_LABEL, MSG_EXISTING_PATTERN_CHOICE, MSG_NEW_PATTERN_SOURCE_CHOICE,
};
use llamatron_strings::text::window::MSG_WINDOW_ADD_PATTERN;

use crate::description::page::UiPageDescription;
use crate::testing::constants::{
    ADD_KEY, AFTER_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, TEST_SCENE, TEST_TRACK,
};
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};

/// A name the tests' set has no pattern of.
const NEW_PATTERN: &str = "added tune";
const RENAME_KEY: Key = Key::Character('n');

/// A clip's patterns that name one pattern twice, another between and one after.
const REPEATING_PATTERNS: [&str; 4] =
    [REPEATED_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, AFTER_PATTERN];
/// The places of that row, counted from 0: the pattern between, and the second of the repeated one.
const BETWEEN_PLACE: usize = 1;
const REPEATED_AGAIN_PLACE: usize = 2;

fn undo(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
}

/// The reader on the tests' clip's page, which opens on its patterns.
fn on_clip() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    reader
}

#[test]
fn a_clips_add_button_and_ctrl_n_add_a_pattern_chosen_or_new() {
    let mut reader = on_clip();
    let before = reader.clip_patterns();
    reader.click(MSG_WINDOW_ADD_PATTERN, UiClickCount::Single);
    assert_eq!(
        reader.subwindow_rows(),
        [MSG_EXISTING_PATTERN_CHOICE, MSG_NEW_PATTERN_SOURCE_CHOICE]
    );
    reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE);
    let offered = reader.subwindow_rows();
    let chosen = offered.first().expect("the track's kind has patterns").clone();
    reader.click_subwindow_row(&chosen);
    assert_eq!(reader.clip_patterns(), [before.clone(), vec![chosen]].concat());
    undo(&mut reader);
    assert_eq!(reader.clip_patterns(), before);
    reader.press(ADD_KEY);
    reader.click_subwindow_row(MSG_NEW_PATTERN_SOURCE_CHOICE);
    reader.type_in_box(NEW_PATTERN);
    reader.press(Key::Enter);
    assert_eq!(reader.clip_patterns().last().map(String::as_str), Some(NEW_PATTERN));
}

/// The places of the names in the row, from the left.
fn name_places(reader: &UiDescriptionReader) -> Vec<Focus> {
    let places = reader.page().map(UiPageDescription::places).unwrap_or_default();
    let places = places.into_iter().map(|(_, place)| place);
    places.filter(|place| matches!(place, Focus::Row(_))).collect()
}

/// The reader on the tests' clip's page, its own patterns taken out and the repeating ones added: each new name made in a
/// box, a name already made chosen among the existing ones.
fn on_clip_repeating_a_pattern() -> UiDescriptionReader {
    let mut reader = on_clip();
    let own = reader.clip_patterns();
    for name in REPEATING_PATTERNS {
        let is_made = reader.clip_patterns().iter().any(|each| each == name);
        reader.press(ADD_KEY);
        if is_made {
            reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE);
            reader.click_subwindow_row(name);
        } else {
            reader.click_subwindow_row(MSG_NEW_PATTERN_SOURCE_CHOICE);
            reader.type_in_box(name);
            reader.press(Key::Enter);
        }
    }
    for name in &own {
        reader.click(name, UiClickCount::Single);
        reader.press(Key::Backspace);
    }
    assert_eq!(reader.clip_patterns(), REPEATING_PATTERNS);
    reader
}

/// Each pattern's name and then its count is a place of its own, those of the second place of a repeated pattern too, and
/// ENTER on a name shows that pattern's notes.
#[test]
fn right_goes_along_the_names_and_counts_and_enter_shows_the_notes_of_the_pattern() {
    let mut reader = on_clip_repeating_a_pattern();
    reader.click_place(&name_places(&reader)[0], UiClickCount::Single);
    for place in 0..REPEATING_PATTERNS.len() {
        assert_eq!(reader.cursor(), name_places(&reader).get(place).cloned(), "name {place}");
        reader.press(Key::Enter);
        assert_eq!(reader.chosen_clip_pattern(), Some(place));
        reader.press(Key::Right);
        assert_eq!(reader.cursor_name().as_deref(), Some(MSG_COUNT_LABEL));
        reader.press(Key::Right);
    }
    assert_eq!(reader.cursor(), Some(Focus::NewItem), "the button that adds is after the last");
}

/// A digit, `[` and `]` on a count change that place of the pattern alone.
#[test]
fn a_count_changes_how_many_times_one_place_of_a_pattern_plays() {
    let mut reader = on_clip_repeating_a_pattern();
    let again = name_places(&reader)[REPEATED_AGAIN_PLACE].clone();
    let four = '4';
    let typed = ["x1", "x1", "x4", "x1"];
    let stepped_down = ["x1", "x1", "x3", "x1"];
    reader.click_place(&again, UiClickCount::Single);
    reader.press(Key::Right);
    reader.press(Key::Character(four));
    assert_eq!(reader.clip_pattern_counts(), typed);
    reader.press(Key::Character('['));
    assert_eq!(reader.clip_pattern_counts(), stepped_down);
}

#[test]
fn backspace_on_a_repeated_pattern_of_a_clip_takes_out_the_place_it_is_on() {
    let mut reader = on_clip_repeating_a_pattern();
    let repeated = name_places(&reader)[REPEATED_AGAIN_PLACE].clone();
    reader.click_place(&repeated, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert_eq!(reader.clip_patterns(), [REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN]);
}

#[test]
fn a_repeated_pattern_of_a_clip_dragged_moves_the_place_it_was_dragged_from() {
    let mut reader = on_clip_repeating_a_pattern();
    let names = name_places(&reader);
    reader.carry_place(&names[REPEATED_AGAIN_PLACE], &names[BETWEEN_PLACE]);
    reader.let_go();
    let moved = [REPEATED_PATTERN, REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN];
    assert_eq!(reader.clip_patterns(), moved);
    let on_moved = name_places(&reader)[BETWEEN_PLACE].clone();
    assert_eq!(reader.cursor(), Some(on_moved), "the cursor is on it");
    assert_eq!(reader.chosen_clip_pattern(), Some(BETWEEN_PLACE), "its notes are shown");
}

#[test]
fn backspace_takes_a_pattern_out_of_a_clip_but_never_its_last() {
    let mut reader = on_clip();
    let before = reader.clip_patterns();
    for name in &before {
        reader.click(name, UiClickCount::Single);
        reader.press(Key::Backspace);
    }
    assert_eq!(reader.clip_patterns().len(), 1, "the clip still plays one pattern");
    assert!(reader.status().is_some_and(|status| status.is_refusal), "the last is refused");
}

/// N in the notes renames the pattern shown; a double click on another's name renames that one.
#[test]
fn n_in_the_notes_and_a_double_click_on_a_name_rename_a_pattern() {
    let mut reader = on_clip();
    reader.press(RENAME_KEY);
    reader.type_in_box(NEW_PATTERN);
    reader.press(Key::Enter);
    assert_eq!(reader.clip_patterns().first().map(String::as_str), Some(NEW_PATTERN));


    let mut reader = on_clip_repeating_a_pattern();
    reader.click(BETWEEN_PATTERN, UiClickCount::Double);
    reader.type_in_box(NEW_PATTERN);
    reader.press(Key::Enter);
    let renamed = [REPEATED_PATTERN, NEW_PATTERN, REPEATED_PATTERN, AFTER_PATTERN];
    assert_eq!(reader.clip_patterns(), renamed);
}
