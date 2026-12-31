// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A double click on Stop, as a person makes it on a pattern's piano roll: the first click stops, and the second puts
//! the cursor on the note of the pattern's first step.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_drawing::drawn::Role;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{melodic_pattern, on_pattern};
use crate::testing::constants::LISTEN_KEY;
use crate::testing::UiDescriptionReader;
use crate::window::roll_keys_tests::cursor_cell;

/// The first step of a pattern, and a later one.
const FIRST_STEP: usize = 1;
const LATER_STEP: usize = 3;

/// The row of the note that starts on a step, the topmost of a chord; none where none starts there.
fn row_of_note(reader: &UiDescriptionReader, step: usize) -> Option<String> {
    let notes = reader.pattern_grid().notes(Role::Note);
    notes.into_iter().find(|(_, first, _)| *first == step).map(|(row, ..)| row)
}

/// The page of a melodic pattern with a note on its first step, the cursor on a later step and a higher row; the row of
/// that note.
fn roll_with_a_note_on_its_first_step() -> (UiDescriptionReader, String) {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.press(Key::Home);
    if row_of_note(&reader, FIRST_STEP).is_none() {
        reader.press(Key::Space);
    }
    let row = row_of_note(&reader, FIRST_STEP).expect("a note on the first step");
    reader.move_to_cell((&row, LATER_STEP));
    reader.press(Key::Up);
    assert_ne!(cursor_cell(&reader).0, row, "a higher row");
    (reader, row)
}

/// A double click on Stop while Listen plays stops it and puts the Roll's cursor on the first step, on the note there,
/// the cursor drawn in sight.
#[test]
fn a_double_click_on_stop_puts_the_rolls_cursor_on_the_note_of_the_first_step() {
    let (mut reader, row) = roll_with_a_note_on_its_first_step();
    reader.press(LISTEN_KEY);
    assert!(reader.window().is_playing(), "Listen plays");
    reader.double_click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert!(!reader.window().is_playing(), "Stop stops it");
    assert_eq!(cursor_cell(&reader), (row, FIRST_STEP), "on the note of the first step");
    assert!(!reader.drawn_shapes(Role::Cursor).is_empty(), "the cursor is drawn in sight");
}

/// One click on Stop leaves the cursor where it was.
#[test]
fn one_click_on_stop_leaves_the_rolls_cursor_where_it_was() {
    let (mut reader, _) = roll_with_a_note_on_its_first_step();
    let before = cursor_cell(&reader);
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert_eq!(cursor_cell(&reader), before);
}
