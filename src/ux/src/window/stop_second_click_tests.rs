// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A double click on Stop, as a person makes it on a pattern's piano roll: the first click stops, and the second puts
//! the cursor on the note of the pattern's first step.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_drawing::drawn::Role;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::NotePlace;
use llamatron_session::input::key::Key;

use super::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern, press};
use super::*;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiUserInput};
use crate::window::tests::choose;

/// The first step of a pattern.
const FIRST_STEP: usize = 0;

/// The window on a melodic pattern's Roll with a note on its first step, the cursor on a later step and a higher row.
fn roll_with_a_note_on_its_first_step() -> UiDescriptionReader {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    press(&mut window, &[Key::Home]);
    if note_place(&window).note_under_cursor.is_none() {
        press(&mut window, &[Key::Space]);
    }
    press(&mut window, &[Key::Up, Key::Up, Key::Right, Key::Right]);
    UiDescriptionReader::of(window)
}

/// Where the Roll's cursor is.
fn note_place(window: &UiWindow) -> NotePlace {
    let shown = window.shown_pattern().expect("a pattern's page");
    shown.page(&window.session.document).note_place()
}

/// A double click on Stop while Listen plays stops it and puts the Roll's cursor on the first step, on the note there,
/// the cursor drawn in sight.
#[test]
fn a_double_click_on_stop_puts_the_rolls_cursor_on_the_note_of_the_first_step() {
    let mut reader = roll_with_a_note_on_its_first_step();
    assert_ne!(note_place(reader.window()).step, FIRST_STEP, "the cursor is further on");
    reader.send(choose(Command::Listen));
    assert!(reader.window().is_playing(), "Listen plays");
    reader.send(choose(Command::Stop));
    reader.send(UiUserInput::SecondClick(UiChosenAction { action: Command::Stop }));
    assert!(!reader.window().is_playing(), "Stop stops it");
    let place = note_place(reader.window());
    assert_eq!(place.step, FIRST_STEP, "on the first step");
    assert_eq!(place.note_under_cursor, Some(FIRST_STEP), "on its note");
    assert!(!reader.drawn_shapes(Role::Cursor).is_empty(), "the cursor is drawn in sight");
}

/// One click on Stop leaves the cursor where it was.
#[test]
fn one_click_on_stop_leaves_the_rolls_cursor_where_it_was() {
    let mut reader = roll_with_a_note_on_its_first_step();
    let before = note_place(reader.window());
    reader.send(choose(Command::Stop));
    assert_eq!(note_place(reader.window()), before);
}
