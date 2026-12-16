// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's own editor as a person uses it, on a Timing's Rush steps: ENTER or a double click on the field opens it
//! and ESC goes back to the field; the arrows move along the steps, stopping at either end; Space and ENTER flip a
//! step, as one undo step; a click moves the cursor and a click on the cursor's step flips it; Insert step and Remove
//! step put a step in and take one out, Remove step greyed at the fewest.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::timing::{
    part_steps, TimingPart, MIN_STEP_ROW, MSG_RUSH_STEPS_LABEL,
};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::marks;

use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::UiWindow;

/// The line of the editor's drawing its switches stand on, and the line of the steps' numbers above them.
const SWITCHES_LINE: u32 = 5;
const NUMBERS_LINE: usize = 3;
/// How many steps a new row of switches has.
const NEW_ROW_STEPS: usize = 4;
/// The keys of Undo, Insert step and Remove step.
const UNDO_KEY: Key = Key::Control('z');
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');

/// The name of the Timing generator the tests edit.
fn timing_name() -> String {
    format!("{} {ADDED_GENERATOR}", generators::TIMING)
}

/// A reader on the page of a Timing generator, with every kind of generator added to the tests' set.
fn on_timing_page() -> UiDescriptionReader {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let address = PageAddress::Item { mode: SidebarMode::Generators, name: timing_name() };
    assert!(window.open(address), "the Timing generator's page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    reader
}

/// A reader on the editor of the Timing's Rush steps, opened by ENTER on the field.
fn on_rush_steps() -> UiDescriptionReader {
    let mut reader = on_timing_page();
    assert!(reader.move_to(MSG_RUSH_STEPS_LABEL), "the cursor reaches Rush steps");
    reader.press(Key::Enter);
    assert!(is_on_editor(&reader), "ENTER opens the editor");
    reader
}

fn is_on_editor(reader: &UiDescriptionReader) -> bool {
    matches!(reader.window().page_address(), PageAddress::OwnEditor(_))
}

/// The Rush steps the Timing holds, none where it holds none.
fn rush_steps(reader: &UiDescriptionReader) -> Option<Vec<bool>> {
    let section = GENERATOR_REGISTRY.iter().find(|entry| entry.name == generators::TIMING)?.section;
    let timing = GeneratorAddress::Named { section, name: timing_name() };
    let settings = timing.settings(reader.window().session.document.scope())?;
    part_steps(&settings, TimingPart::Rush)
}

/// The step the editor's cursor is on.
fn cursor_step(reader: &UiDescriptionReader) -> usize {
    reader.window().session.navigation.trail().top().editor_place.step
}

/// The editor's drawing's line of switches.
fn switches_line(reader: &UiDescriptionReader) -> String {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the editor's drawing");
    grid.lines[SWITCHES_LINE as usize].clone()
}

/// A press of the main button on a character of the line of switches, by its column.
fn click_switch(reader: &mut UiDescriptionReader, column: u32, clicks: UiClickCount) {
    let target = reader.details().and_then(|page| page.grid.as_ref()?.target).expect("a target");
    let cell = Some(UiGridCell { line: SWITCHES_LINE, column });
    let button = UiPointerButton::Main;
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

/// The column of the switches' line the cell of a step starts at, the steps' numbers' line read for it.
fn column_of(reader: &UiDescriptionReader, step: usize) -> u32 {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the editor's drawing");
    let numbers = &grid.lines[NUMBERS_LINE];
    let shown = (step + 1).to_string();
    let at = numbers.find(&format!(" {shown} ")).expect("the step's number");
    numbers[..=at].chars().count() as u32
}

#[test]
fn enter_on_a_steps_field_opens_its_editor_and_esc_goes_back_to_the_field() {
    let mut reader = on_rush_steps();
    assert_eq!(reader.cursor(), Some(Focus::GridCell), "the cursor is in the row");
    assert_eq!(cursor_step(&reader), 0);
    reader.press(Key::Escape);
    assert!(!is_on_editor(&reader), "ESC closes the editor");
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_RUSH_STEPS_LABEL), "back on the field");
}

#[test]
fn a_double_click_on_a_steps_field_opens_its_editor() {
    let mut reader = on_timing_page();
    assert!(reader.move_to(MSG_RUSH_STEPS_LABEL), "the cursor reaches Rush steps");
    let place = reader.cursor().expect("the field");
    assert!(reader.click_place(&place, UiClickCount::Double));
    assert!(is_on_editor(&reader), "a double click opens the editor");
}

#[test]
fn space_and_enter_flip_the_cursors_step_each_as_one_undo_step() {
    let mut reader = on_rush_steps();
    assert_eq!(rush_steps(&reader), None, "the Timing holds no Rush steps yet");
    reader.press(Key::Right);
    reader.press(Key::Space);
    assert_eq!(rush_steps(&reader), Some(vec![false, true, false, false]));
    assert!(switches_line(&reader).contains(marks::MSG_TOGGLE_ON), "the step is drawn on");
    reader.press(Key::Enter);
    assert_eq!(rush_steps(&reader), Some(vec![false; NEW_ROW_STEPS]));
    reader.press(UNDO_KEY);
    assert_eq!(rush_steps(&reader), Some(vec![false, true, false, false]), "one undo step a flip");
}

#[test]
fn the_arrows_stop_at_either_end_of_the_row() {
    let mut reader = on_rush_steps();
    reader.press(Key::End);
    let last = cursor_step(&reader);
    assert_eq!(last, NEW_ROW_STEPS - 1, "End goes to the last of a new row's steps");
    reader.press(Key::Right);
    assert_eq!(cursor_step(&reader), last, "Right stops at the last step");
    assert!(is_on_editor(&reader));
    reader.press(Key::Home);
    assert_eq!(cursor_step(&reader), 0);
}

#[test]
fn a_click_moves_the_cursor_and_a_click_on_the_cursors_step_flips_it() {
    let mut reader = on_rush_steps();
    let step = 2;
    let column = column_of(&reader, step);
    click_switch(&mut reader, column, UiClickCount::Single);
    assert_eq!(cursor_step(&reader), step, "a click moves the cursor");
    assert_eq!(rush_steps(&reader), None, "and flips nothing");
    click_switch(&mut reader, column, UiClickCount::Single);
    assert_eq!(
        rush_steps(&reader),
        Some(vec![false, false, true, false]),
        "a click on the cursor flips"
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
