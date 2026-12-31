// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the row of steps in a box of settings as a person uses it, on the boxes of Timing.

use llamatron_drawing::drawn::Role;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::timing::{
    part_steps, TimingPart, MIN_STEP_ROW, MSG_DRAG_STEPS_LABEL, MSG_RUSH_HEADING,
    MSG_RUSH_STEPS_LABEL,
};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_STEPS_SHORT_LABEL;

use crate::testing::constants::{INSERT_STEP_KEY, REMOVE_STEP_KEY, UNDO_KEY};
use crate::testing::live_pages::{reader_on_generator, test_clip_generator};
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiGridCell, UiPointerButton};

const NUMBERS_LINE: usize = 0;
const SWITCHES_LINE: u32 = 1;
/// How many steps a new row of switches has.
const NEW_ROW_STEPS: usize = 4;

/// A reader on the first of the steps of Rush of a clip's Timing, with every part on.
fn on_rush_steps() -> UiDescriptionReader {
    let mut reader = reader_on_generator(generators::RUSH);
    reader.move_to(MSG_RUSH_STEPS_LABEL);
    reader.press(Key::Home);
    reader
}

fn rush_steps(reader: &UiDescriptionReader) -> Option<Vec<bool>> {
    let rush = test_clip_generator(&reader.window().session.document, generators::RUSH);
    let settings = rush.settings(reader.window().session.document.scope())?;
    part_steps(&settings, TimingPart::Rush)
}

fn cursor_step(reader: &UiDescriptionReader) -> usize {
    reader.window().session.navigation.trail().top().editor_step
}

/// The label of the row that the cursor is in, with its step.
fn cursor(reader: &UiDescriptionReader) -> (String, usize) {
    (reader.cursor_name().unwrap_or_default(), cursor_step(reader))
}

/// The column of a step's number, which is in the middle of its cell.
fn column_of(reader: &UiDescriptionReader, step: usize) -> u32 {
    let drawing = reader.drawing().expect("the steps' drawing");
    let numbers = &drawing.lines[NUMBERS_LINE];
    let at = numbers.find(&(step + 1).to_string()).expect("the step's number");
    numbers[..at].chars().count() as u32
}

#[test]
fn space_and_enter_flip_the_cursors_step_each_as_one_undo_step() {
    let mut reader = on_rush_steps();
    let is_drawn_on = |reader: &UiDescriptionReader| !reader.drawn_shapes(Role::Gauge).is_empty();
    reader.press(Key::Right);
    reader.press(Key::Space);
    assert_eq!(rush_steps(&reader), Some(vec![false, true, false, false]));
    assert!(is_drawn_on(&reader), "the step is drawn on");
    reader.press(Key::Enter);
    assert_eq!(rush_steps(&reader), Some(vec![false; NEW_ROW_STEPS]));
    reader.press(UNDO_KEY);
    assert_eq!(rush_steps(&reader), Some(vec![false, true, false, false]), "one undo step a flip");
}

#[test]
fn left_and_right_go_along_the_steps_and_on_to_the_box_beside() {
    let mut reader = on_rush_steps();
    let last = NEW_ROW_STEPS - 1;
    let (rush, drag) = (MSG_RUSH_STEPS_LABEL.to_string(), MSG_DRAG_STEPS_LABEL.to_string());
    reader.press(Key::Right);
    assert_eq!(cursor(&reader), (rush.clone(), 1));
    reader.press(Key::End);
    assert_eq!(cursor(&reader), (rush.clone(), last));
    reader.press(Key::Right);
    assert_eq!(cursor(&reader), (drag, 0), "Right goes on to the first step of the next box");
    reader.press(Key::Left);
    assert_eq!(cursor(&reader), (rush, last), "Left goes back to the last step");
}

#[test]
fn a_click_on_a_step_away_from_the_cursor_flips_it_and_moves_the_cursor_there() {
    let mut reader = on_rush_steps();
    let step = 2;
    let cell = UiGridCell::new(SWITCHES_LINE, column_of(&reader, step));
    reader.click_drawing(cell, (UiPointerButton::Main, UiClickCount::Single));
    assert_eq!(cursor_step(&reader), step, "a click moves the cursor");
    assert_eq!(rush_steps(&reader), Some(vec![false, false, true, false]), "and flips the step");
    reader.click_drawing(cell, (UiPointerButton::Main, UiClickCount::Double));
    assert_eq!(
        rush_steps(&reader),
        Some(vec![false, false, true, false]),
        "the second of two clicks flips nothing more"
    );
}

#[test]
fn insert_step_and_remove_step_change_the_rows_count_never_below_its_fewest() {
    let mut reader = on_rush_steps();
    reader.press(Key::Space);
    reader.press(INSERT_STEP_KEY);
    assert_eq!(
        rush_steps(&reader),
        Some(vec![false, true, false, false, false]),
        "a step put in before"
    );
    for _ in 0..NEW_ROW_STEPS {
        reader.press(REMOVE_STEP_KEY);
    }
    // Each Remove step takes out the cursor's first step, the step left the last of the five.
    let fewest = vec![false; MIN_STEP_ROW as usize];
    assert_eq!(rush_steps(&reader), Some(fewest.clone()));
    assert_eq!(reader.window().availability(Command::RemoveStep), Availability::Disabled);
    reader.press(REMOVE_STEP_KEY);
    assert_eq!(rush_steps(&reader), Some(fewest), "the fewest steps stay");
}

#[test]
fn the_steps_field_adds_steps_that_are_off_and_takes_out_the_last_ones() {
    let mut reader = reader_on_generator(generators::RUSH);
    reader.move_to(MSG_RUSH_HEADING);
    reader.move_to(MSG_STEPS_SHORT_LABEL);
    reader.press(Key::Character(']'));
    assert_eq!(rush_steps(&reader), Some(vec![false; NEW_ROW_STEPS + 1]));
    reader.press(Key::Character('['));
    reader.press(Key::Character('['));
    assert_eq!(rush_steps(&reader), Some(vec![false; NEW_ROW_STEPS - 1]));
}
