// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of a clip's patterns as a person uses it: adding, choosing, renaming, repeating and taking out a pattern, each
//! change undone as one step.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::MSG_COUNT_LABEL;
use llamatron_strings::text::window::MSG_WINDOW_ADD_PATTERN;

use crate::testing::constants::{
    ADD_KEY, AFTER_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, TEST_SCENE, TEST_TRACK, UNDO_KEY,
};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// A name the tests' set has no pattern of.
const NEW_PATTERN: &str = "added tune";
/// The title of the window that chooses a pattern for the tests' clip.
const PATTERN_FOR_CLIP: &str = "Pattern for chords, in intro";
const RENAME_KEY: Key = Key::Character('n');

/// A clip's patterns that name one pattern twice, another between and one after.
const REPEATING_PATTERNS: [&str; 4] =
    [REPEATED_PATTERN, BETWEEN_PATTERN, REPEATED_PATTERN, AFTER_PATTERN];
/// The places of that row, counted from 0: the pattern between, and the second of the repeated one.
const BETWEEN_PLACE: usize = 1;
const REPEATED_AGAIN_PLACE: usize = 2;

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
    assert_eq!(reader.subwindow_title(), Some(PATTERN_FOR_CLIP));
    let chosen = reader.tiles().last().expect("the track's kind has patterns").clone();
    reader.take_tile(&chosen);
    assert_eq!(reader.clip_patterns(), [before.clone(), vec![chosen]].concat());
    reader.press(UNDO_KEY);
    assert_eq!(reader.clip_patterns(), before);
    reader.press(ADD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PATTERN_FOR_CLIP), "so does Ctrl+N");
    reader.press(ADD_KEY);
    assert!(!reader.is_subwindow_open(), "a new pattern closes the window");
    let after = reader.clip_patterns();
    let (added, own) = after.split_last().expect("the clip has patterns");
    assert_eq!(own, before);
    assert!(!before.contains(added), "{added} is new");
    assert_eq!(reader.chosen_clip_pattern(), Some(before.len()), "the new one is shown");
}

/// The reader on the tests' clip's page, its own patterns taken out and the repeating ones added, each new one renamed.
fn on_clip_repeating_a_pattern() -> UiDescriptionReader {
    let mut reader = on_clip();
    let own = reader.clip_patterns();
    for name in REPEATING_PATTERNS {
        let is_made = reader.clip_patterns().iter().any(|each| each == name);
        reader.press(ADD_KEY);
        if is_made {
            reader.take_tile(name);
        } else {
            reader.press(ADD_KEY);
            reader.press(RENAME_KEY);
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
/// ENTER on a name shows that pattern's notes. Right goes on from + Pattern to the buttons, and Left back.
#[test]
fn right_goes_along_the_names_and_counts_and_enter_shows_the_notes_of_the_pattern() {
    let mut reader = on_clip_repeating_a_pattern();
    let names = reader.clip_pattern_places();
    reader.click_place(&names[0], UiClickCount::Single);
    for place in 0..names.len() {
        assert_eq!(reader.cursor(), names.get(place).cloned(), "name {place}");
        reader.press(Key::Enter);
        assert_eq!(reader.chosen_clip_pattern(), Some(place));
        reader.arrow_to(Key::Right, MSG_COUNT_LABEL);
        match names.get(place + 1) {
            Some(next) => reader.arrow_to(Key::Right, next.clone()),
            None => reader.arrow_to(Key::Right, MSG_WINDOW_ADD_PATTERN),
        }
    }
    reader.arrow_to(Key::Right, Focus::Button(Command::ClipSettings));
    reader.arrow_to(Key::Right, Focus::Button(Command::Fades));
    reader.arrow_to(Key::Left, Focus::Button(Command::ClipSettings));
    reader.arrow_to(Key::Left, MSG_WINDOW_ADD_PATTERN);
}

/// A digit, `[` and `]` on a count change that place of the pattern alone.
#[test]
fn a_count_changes_how_many_times_one_place_of_a_pattern_plays() {
    let mut reader = on_clip_repeating_a_pattern();
    let again = reader.clip_pattern_places()[REPEATED_AGAIN_PLACE].clone();
    let four = '4';
    let typed = ["x1", "x1", "x4", "x1"];
    let stepped_down = ["x1", "x1", "x3", "x1"];
    reader.click_place(&again, UiClickCount::Single);
    reader.arrow_to(Key::Right, MSG_COUNT_LABEL);
    reader.press(Key::Character(four));
    assert_eq!(reader.clip_pattern_counts(), typed);
    reader.press(Key::Character('['));
    assert_eq!(reader.clip_pattern_counts(), stepped_down);
}

#[test]
fn backspace_on_a_repeated_pattern_of_a_clip_takes_out_the_place_it_is_on() {
    let mut reader = on_clip_repeating_a_pattern();
    let repeated = reader.clip_pattern_places()[REPEATED_AGAIN_PLACE].clone();
    reader.click_place(&repeated, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert_eq!(reader.clip_patterns(), [REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN]);
}

#[test]
fn a_repeated_pattern_of_a_clip_dragged_moves_the_place_it_was_dragged_from() {
    let mut reader = on_clip_repeating_a_pattern();
    let names = reader.clip_pattern_places();
    reader.carry_place(&names[REPEATED_AGAIN_PLACE], &names[BETWEEN_PLACE]);
    reader.let_go();
    let moved = [REPEATED_PATTERN, REPEATED_PATTERN, BETWEEN_PATTERN, AFTER_PATTERN];
    assert_eq!(reader.clip_patterns(), moved);
    let on_moved = reader.clip_pattern_places()[BETWEEN_PLACE].clone();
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
