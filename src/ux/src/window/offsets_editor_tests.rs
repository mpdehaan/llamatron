// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Arp's offsets editor as a person uses it: ENTER on Offsets opens it with no steps, Insert step puts one in at
//! none, and Remove step on the last takes the offsets out; a click at a height of the gauge sets the step there, a drag
//! up and down sets it where the pointer stands, past the top holding there, as one undo step; a right click blanks it
//! and Space switches it back to none; `[` and `]` step it and digits type it, a number's digits one undo step.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_drawing::row_grid::LABEL_WIDTH;
use llamatron_drawing::step_row::GAUGE_LEVELS;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::objects::generators::arp::{MSG_OFFSETS_LABEL, OFFSETS};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;

use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::UiWindow;

/// The line of the editor's drawing the gauge's zero line stands on, under the remark, a blank line, the top rule,
/// the steps' numbers, the rule between and the levels above zero.
const ZERO_LINE: i64 = 5 + GAUGE_LEVELS;
/// A column of the first step's cell: past the bar, the row's label and the bar after it, two characters in.
const FIRST_STEP_COLUMN: u32 = LABEL_WIDTH as u32 + 4;
/// The keys of Undo, Insert step and Remove step.
const UNDO_KEY: Key = Key::Control('z');
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');

/// The name of the Arp the tests edit.
fn arp_name() -> String {
    format!("{} {ADDED_GENERATOR}", generators::ARP)
}

/// A reader on the editor of an Arp's offsets, opened by ENTER on the field, with one step put in.
fn on_offsets() -> UiDescriptionReader {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let address = PageAddress::Item { mode: SidebarMode::Generators, name: arp_name() };
    assert!(window.open(address), "the Arp's page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    assert!(reader.move_to(MSG_OFFSETS_LABEL), "the cursor reaches Offsets");
    reader.press(Key::Enter);
    assert!(
        matches!(reader.window().page_address(), PageAddress::OwnEditor(_)),
        "ENTER opens the editor"
    );
    assert_eq!(offsets(&reader), None, "the Arp holds no offsets yet");
    reader.press(INSERT_STEP_KEY);
    reader
}

/// The offsets the Arp holds, none where it holds none.
fn offsets(reader: &UiDescriptionReader) -> Option<Vec<Option<i64>>> {
    let section = GENERATOR_REGISTRY.iter().find(|entry| entry.name == generators::ARP)?.section;
    let arp = GeneratorAddress::Named { section, name: arp_name() };
    arp.settings(reader.window().session.document.scope())?.own(&OFFSETS)
}

/// The character of the gauge at a level, on the first step.
fn at_level(level: i64) -> UiGridCell {
    let line = u32::try_from(ZERO_LINE - level).expect("a line of the drawing");
    UiGridCell { line, column: FIRST_STEP_COLUMN }
}

/// A press of a button on the gauge's first step at a level.
fn press_at(reader: &mut UiDescriptionReader, level: i64, button: UiPointerButton) {
    let target = reader.details().and_then(|page| page.grid.as_ref()?.target).expect("a target");
    let (clicks, cell) = (UiClickCount::Single, Some(at_level(level)));
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

#[test]
fn insert_step_puts_in_a_step_at_none_and_remove_step_on_the_last_takes_the_offsets_out() {
    let mut reader = on_offsets();
    assert_eq!(offsets(&reader), Some(vec![Some(0)]));
    reader.press(REMOVE_STEP_KEY);
    assert_eq!(offsets(&reader), None, "no step left leaves the offsets out");
}

#[test]
fn a_click_at_a_height_sets_the_step_there_a_right_click_blanks_it_and_space_gives_it_back() {
    let mut reader = on_offsets();
    let level = 3;
    press_at(&mut reader, level, UiPointerButton::Main);
    assert_eq!(offsets(&reader), Some(vec![Some(level)]));
    press_at(&mut reader, -level, UiPointerButton::Main);
    assert_eq!(offsets(&reader), Some(vec![Some(-level)]), "below the zero line");
    press_at(&mut reader, level, UiPointerButton::Secondary);
    assert_eq!(offsets(&reader), Some(vec![None]), "a right click blanks it, silent");
    reader.press(Key::Space);
    assert_eq!(offsets(&reader), Some(vec![Some(0)]));
}

#[test]
fn a_drag_up_and_down_sets_the_step_where_the_pointer_stands_as_one_undo_step() {
    let mut reader = on_offsets();
    let (start, up, down) = (1, 4, -2);
    assert!(reader.drag_in_drawing(at_level(start), &[at_level(up), at_level(down)]));
    assert_eq!(offsets(&reader), Some(vec![Some(down)]));
    reader.press(UNDO_KEY);
    assert_eq!(offsets(&reader), Some(vec![Some(0)]), "the drag is one undo step");
    let past_the_top = at_level(GAUGE_LEVELS + up);
    assert!(reader.drag_in_drawing(at_level(start), &[past_the_top]));
    assert_eq!(offsets(&reader), Some(vec![Some(GAUGE_LEVELS)]), "past the top holds at the top");
}

#[test]
fn brackets_step_the_number_and_its_digits_type_it_as_one_undo_step() {
    let mut reader = on_offsets();
    reader.press(Key::Character(']'));
    reader.press(Key::Character(']'));
    reader.press(Key::Character('['));
    assert_eq!(offsets(&reader), Some(vec![Some(1)]));
    let twelve = "12";
    for digit in twelve.chars() {
        reader.press(Key::Character(digit));
    }
    let typed = twelve.parse().expect("a number");
    assert_eq!(offsets(&reader), Some(vec![Some(typed)]));
    reader.press(UNDO_KEY);
    assert_eq!(offsets(&reader), Some(vec![Some(1)]), "the number's digits are one undo step");
}
