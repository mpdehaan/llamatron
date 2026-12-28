// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's Arpeggio edited as a person edits it, on the page an Arp's Offsets opens: ENTER or a double click on the
//! field opens it with no steps, Insert step puts one in at none and Remove step on the last takes the
//! arpeggio out; a click at a height of the gauge sets the step there, a second asks its number in a box, and a right
//! click blanks it; `[` and `]` step it and its digits type it.

use llamatron_drawing::row_grid::LABEL_WIDTH;
use llamatron_drawing::step_row::GAUGE_LEVELS;
use llamatron_model::pages::own_editors::{EditedSetting, HeldSteps};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::marks::{MSG_NONE_SHOWN, MSG_SET_SHOWN};
use llamatron_strings::synths::{MSG_ARPEGGIO_LABEL, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL};

use crate::testing::constants::MATRIX_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};

/// The line of the editor's drawing the gauge's zero line stands on, under the blank line where a remark would stand,
/// the top rule, the steps' numbers, the rule between and the levels above zero.
const ZERO_LINE: i64 = 4 + GAUGE_LEVELS;
/// A column of the first step's cell: past the bar, the row's label and the bar after it, two characters in.
const FIRST_STEP_COLUMN: u32 = LABEL_WIDTH as u32 + 4;
/// The line of the steps' numbers.
const NUMBERS_LINE: u32 = 2;
/// The keys of Undo, Insert step and Remove step.
const UNDO_KEY: Key = Key::Control('z');
const INSERT_STEP_KEY: Key = Key::Character('i');
const REMOVE_STEP_KEY: Key = Key::Character('d');

/// A reader on the Oscillators tab of a track's instrument whose Type is the one that shows Arpeggio, chosen by a
/// click on Type and one on its row of the picker.
pub(super) fn on_arpeggio_field() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(MATRIX_TRACK), "the track's Instrument page opens");
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    assert!(reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single), "Type's picker opens");
    for row in reader.subwindow_rows() {
        assert!(reader.click_subwindow_row(&row), "{row} is offered");
        if reader.field(MSG_ARPEGGIO_LABEL).is_some() {
            return reader;
        }
        assert!(reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single), "Type's picker opens");
    }
    panic!("no Type shows Arpeggio");
}

/// Whether the page shown is a setting's own editor.
fn is_on_editor(reader: &UiDescriptionReader) -> bool {
    matches!(reader.window().page_address(), PageAddress::OwnEditor(_))
}

/// A reader on the Arpeggio's editor, opened by ENTER on the field, with one step put in.
pub(super) fn on_arpeggio() -> UiDescriptionReader {
    let mut reader = on_arpeggio_field();
    assert!(reader.move_to(MSG_ARPEGGIO_LABEL), "the cursor reaches Arpeggio");
    reader.press(Key::Enter);
    assert!(is_on_editor(&reader), "ENTER opens the editor");
    assert_eq!(steps(&reader), Vec::new(), "the SID holds no arpeggio yet");
    reader.press(INSERT_STEP_KEY);
    reader
}

/// The setting the open editor edits.
fn edited(reader: &UiDescriptionReader) -> EditedSetting {
    match reader.window().page_address() {
        PageAddress::OwnEditor(edited) => edited.clone(),
        shown => panic!("the editor is open, not {shown:?}"),
    }
}

/// The steps the arpeggio has as its editor reads them, none where it has none.
fn steps(reader: &UiDescriptionReader) -> Vec<Option<i64>> {
    let edited = edited(reader);
    let editor = edited.editor().expect("the arpeggio's editor");
    let scope = reader.window().session.document.scope();
    match editor.held(&edited.rows, scope) {
        Some(HeldSteps::Numbers(numbers)) => numbers,
        held => panic!("a row of numbers, not {held:?}"),
    }
}

/// The character of the gauge at a level, on the first step.
fn at_level(level: i64) -> UiGridCell {
    let line = u32::try_from(ZERO_LINE - level).expect("a line of the drawing");
    UiGridCell::new(line, FIRST_STEP_COLUMN)
}

/// A press of a button on the gauge's first step at a level.
fn press_at(reader: &mut UiDescriptionReader, level: i64, button: UiPointerButton) {
    click_at(reader, level, (button, UiClickCount::Single));
}

/// A press of a button on the gauge's first step at a level, the first click or the second.
fn click_at(
    reader: &mut UiDescriptionReader,
    level: i64,
    (button, clicks): (UiPointerButton, UiClickCount),
) {
    let target = reader.details().and_then(|page| page.grid.as_ref()?.target).expect("a target");
    let cell = Some(at_level(level));
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

#[test]
fn insert_step_puts_in_a_step_at_none_and_remove_step_on_the_last_takes_the_arpeggio_out() {
    let mut reader = on_arpeggio();
    assert_eq!(steps(&reader), vec![Some(0)]);
    reader.press(Key::Escape);
    assert_eq!(reader.value(MSG_ARPEGGIO_LABEL), Some(MSG_SET_SHOWN), "its field says so");
    reader.press(Key::Enter);
    reader.press(REMOVE_STEP_KEY);
    assert_eq!(steps(&reader), Vec::new(), "no step left leaves the arpeggio out");
    reader.press(Key::Escape);
    assert_eq!(reader.value(MSG_ARPEGGIO_LABEL), Some(MSG_NONE_SHOWN), "its field says so");
}

#[test]
fn a_press_on_a_steps_number_that_moves_before_it_is_let_go_leaves_the_step_as_it_was() {
    let mut reader = on_arpeggio();
    let on_number = UiGridCell::new(NUMBERS_LINE, FIRST_STEP_COLUMN);
    assert!(reader.drag_in_drawing(on_number, &[on_number]), "the editor is drawn");
    assert_eq!(steps(&reader), vec![Some(0)]);
}

#[test]
fn a_double_click_on_arpeggio_opens_its_editor() {
    let mut reader = on_arpeggio_field();
    assert!(reader.click(MSG_ARPEGGIO_LABEL, UiClickCount::Double), "the field is clicked twice");
    assert!(is_on_editor(&reader), "a double click opens the editor");
    reader.press(Key::Escape);
    assert!(!is_on_editor(&reader), "ESC goes back");
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_ARPEGGIO_LABEL), "back on the field");
}

#[test]
fn the_editors_part_of_the_path_stands_after_the_instrument_page_its_field_stands_on() {
    let mut reader = on_arpeggio_field();
    let on_field = reader.path();
    let color = |reader: &UiDescriptionReader| reader.details().map(|page| page.color);
    let field_color = color(&reader);
    assert!(reader.move_to(MSG_ARPEGGIO_LABEL), "the cursor reaches Arpeggio");
    reader.press(Key::Enter);
    assert!(is_on_editor(&reader), "ENTER opens the editor");
    let expected = [on_field, vec![MSG_ARPEGGIO_LABEL.to_string()]].concat();
    assert_eq!(reader.path(), expected, "the editor's part follows the Instrument page's");
    assert_eq!(color(&reader), field_color, "the editor is in the Instrument page's group");
}

#[test]
fn a_double_click_on_a_gauge_asks_the_number_its_first_click_set_in_a_box() {
    let mut reader = on_arpeggio();
    let (level, answered) = (3, 7);
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        click_at(&mut reader, level, (UiPointerButton::Main, clicks));
    }
    assert_eq!(reader.box_text(), Some(level.to_string().as_str()));
    assert!(reader.type_in_box(&answered.to_string()));
    reader.press(Key::Enter);
    assert_eq!(steps(&reader), vec![Some(answered)]);
    reader.press(UNDO_KEY);
    assert_eq!(steps(&reader), vec![Some(level)], "the answer is one undo step");
}

#[test]
fn a_click_at_a_height_sets_the_step_there_and_a_right_click_blanks_it() {
    let mut reader = on_arpeggio();
    let level = 3;
    press_at(&mut reader, level, UiPointerButton::Main);
    assert_eq!(steps(&reader), vec![Some(level)]);
    press_at(&mut reader, -level, UiPointerButton::Main);
    assert_eq!(steps(&reader), vec![Some(-level)], "below the zero line");
    press_at(&mut reader, level, UiPointerButton::Secondary);
    assert_eq!(steps(&reader), vec![None], "a right click blanks it, silent");
}

#[test]
fn brackets_step_the_step_and_its_digits_type_it_as_one_undo_step() {
    let mut reader = on_arpeggio();
    reader.press(Key::Character(']'));
    reader.press(Key::Character(']'));
    reader.press(Key::Character('['));
    assert_eq!(steps(&reader), vec![Some(1)]);
    let typed = 12;
    for digit in typed.to_string().chars() {
        reader.press(Key::Character(digit));
    }
    assert_eq!(steps(&reader), vec![Some(typed)]);
    reader.press(UNDO_KEY);
    assert_eq!(steps(&reader), vec![Some(1)], "the number's digits are one undo step");
}
