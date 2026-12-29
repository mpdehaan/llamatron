// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A double click on Stop, as a person makes it on a pattern editor (3549 A): the first click stops, the second puts
//! the cursor on the pattern's first step, on the piano roll on the note there; and Stop is never grayed out.

use llamatron_drawing::drawn::Role;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::NotePlace;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;

use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, press, wizard_song,
};
use super::*;
use crate::testing::constants::MANIPULATED_STEP;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiRowsScroll, UiUserInput};
use crate::window::tests::choose;

/// The first step of a pattern.
const FIRST_STEP: usize = 0;

/// The window on a melodic pattern's Roll, its first step holding a note, the cursor on a later step and a higher row.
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

/// A double click on Stop: its first click chooses it, its second the second click.
fn double_click_stop(reader: &mut UiDescriptionReader) {
    reader.send(choose(Command::Stop));
    reader.send(UiUserInput::SecondClick(UiChosenAction { action: Command::Stop }));
}

/// A double click on Stop while Listen plays stops it and puts the Roll's cursor on the first step, on the note there,
/// the cursor drawn in sight.
#[test]
fn a_double_click_on_stop_puts_the_rolls_cursor_on_the_note_of_the_first_step() {
    let mut reader = roll_with_a_note_on_its_first_step();
    assert_ne!(note_place(reader.window()).step, FIRST_STEP, "the cursor stands further on");
    reader.send(choose(Command::Listen));
    assert!(reader.window().is_playing(), "Listen plays");
    double_click_stop(&mut reader);
    assert!(!reader.window().is_playing(), "Stop stops it");
    let place = note_place(reader.window());
    assert_eq!(place.step, FIRST_STEP, "on the first step");
    assert_eq!(place.note_under_cursor, Some(FIRST_STEP), "on its note");
    assert!(!reader.drawn_shapes(Role::Cursor).is_empty(), "the cursor is drawn in sight");
}

/// The Roll's rows scrolled away from the note of the first step, the cursor on it already: a double click on Stop shows
/// it again.
#[test]
fn a_double_click_on_stop_shows_the_rolls_cursor_where_its_rows_were_scrolled_away() {
    let mut reader = roll_with_a_note_on_its_first_step();
    double_click_stop(&mut reader);
    reader.send(UiUserInput::Rows(UiRowsScroll { first: 0 }));
    assert!(reader.drawn_shapes(Role::Cursor).is_empty(), "the cursor's row is off screen");
    double_click_stop(&mut reader);
    assert!(!reader.drawn_shapes(Role::Cursor).is_empty(), "the cursor is drawn in sight");
}

/// Where the first step holds no note, a double click on Stop puts the Roll's cursor on it on the row it stood on.
#[test]
fn a_double_click_on_stop_with_no_note_on_the_first_step_keeps_the_rolls_row() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    press(&mut window, &[Key::Home]);
    if note_place(&window).note_under_cursor.is_some() {
        press(&mut window, &[Key::Backspace]);
    }
    press(&mut window, &[Key::Up, Key::Right, Key::Right]);
    let row = note_place(&window).note;
    let mut reader = UiDescriptionReader::of(window);
    double_click_stop(&mut reader);
    let place = note_place(reader.window());
    assert_eq!(place.step, FIRST_STEP, "on the first step");
    assert_eq!(place.note, row, "on the row it stood on");
}

/// With the cursor on one of the pattern's fields over the Roll, a double click on Stop puts the cursor in the Roll on
/// its first step, the keys going to the page.
#[test]
fn a_double_click_on_stop_from_a_field_puts_the_cursor_on_the_rolls_first_step() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    let visit = window.session.navigation.trail_mut().top_mut();
    visit.show_tab(Some(tabs::ROLL));
    visit.cursor = Some(Focus::Tab(tabs::ROLL));
    assert_eq!(note_place(&window).step, MANIPULATED_STEP);
    let mut reader = UiDescriptionReader::of(window);
    double_click_stop(&mut reader);
    assert_eq!(reader.cursor(), Some(Focus::GridCell), "the cursor is in the Roll");
    assert_eq!(note_place(reader.window()).step, FIRST_STEP, "on the first step");
    assert_eq!(reader.window().session.navigation.region(), KeyRegion::Page);
}

/// One click on Stop leaves the cursor where it was.
#[test]
fn one_click_on_stop_leaves_the_rolls_cursor_where_it_was() {
    let mut reader = roll_with_a_note_on_its_first_step();
    let before = note_place(reader.window());
    reader.send(choose(Command::Stop));
    assert_eq!(note_place(reader.window()), before);
}

/// Stop under a pattern's page is lit while nothing plays, never grayed out, so that it can be double clicked at any
/// time.
#[test]
fn stop_is_lit_while_nothing_plays() {
    let reader = roll_with_a_note_on_its_first_step();
    assert!(!reader.window().is_playing(), "nothing plays");
    let buttons = reader.details().map(|details| details.buttons.clone()).unwrap_or_default();
    let stop = buttons
        .iter()
        .find(|button| button.action == Command::Stop)
        .expect("Stop stands under the page");
    assert_eq!(stop.availability, Availability::Enabled);
}
