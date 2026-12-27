// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's slots as a person edits them, on the draw's page under its settings: Down from the last setting goes into
//! them and Up comes back; a click anywhere over a slot puts the cursor in it; digits and a minus type its number, one
//! undo step, `[` and `]` step it, a double click asks it in a box, and `Bksp` and a right click empty it;
//! Insert step and Remove step change the count that the Slots setting shows, and the setting the row; and a number
//! stays between Value Min and Value Max.

use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_DRAW_CONDITIONS_REDRAW_LABEL, MSG_DRAW_SLOTS_LABEL, MSG_DRAW_VALUE_MAX_LABEL,
    MSG_DRAW_VALUE_MIN_LABEL,
};

use crate::testing::constants::{INSERT_STEP_KEY, REMOVE_STEP_KEY, UNDO_KEY};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::{
    UiClickCount, UiGlassRoom, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};

/// A draw of the tests' set that has no numbers of its own.
const EMPTY_DRAW: &str = "HD";
/// The slots a draw without its own has, and the most it can have.
const STARTING_SLOTS: usize = 8;
const MOST_SLOTS: usize = 64;
/// The first slots a test looks at.
const SLOTS_LOOKED_AT: usize = 3;
/// The lines of the row's drawing: the slots' numbers and their values.
const NUMBERS_LINE: u32 = 2;
const VALUES_LINE: u32 = 4;
/// The keys `[` and `]`, and a minus.
const STEP_DOWN_KEY: Key = Key::Character('[');
const STEP_UP_KEY: Key = Key::Character(']');
const MINUS_KEY: Key = Key::Character('-');
/// Presses of Down that pass every setting of a draw's page, from its tab into its slots.
const DOWNS_TO_THE_SLOTS: usize = 6;
/// A glass that has no room for a draw's every slot.
const NARROW: UiGlassRoom = UiGlassRoom { lines: 40, columns: 60 };

/// A reader on the page of the draw that has no numbers, the keys on the page.
fn on_empty_draw() -> UiDescriptionReader {
    let mut window = test_window();
    let address = PageAddress::Item { mode: SidebarMode::Draws, name: EMPTY_DRAW.to_string() };
    assert!(window.open(address), "the draw's page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    reader
}

/// A reader in the slots, reached by Down from the last setting.
pub(super) fn in_slots() -> UiDescriptionReader {
    let mut reader = on_empty_draw();
    assert!(reader.move_to(MSG_DRAW_CONDITIONS_REDRAW_LABEL), "the last setting is reached");
    reader.press(Key::Down);
    assert!(is_in_slots(&reader), "Down goes into the slots");
    reader
}

fn is_in_slots(reader: &UiDescriptionReader) -> bool {
    reader.window().page_cursor_place() == Some(Focus::GridCell)
}

/// The draw's slots as the set has them, the blank ones it starts with where it has none.
fn slots(reader: &UiDescriptionReader) -> Vec<Option<i64>> {
    reader.window().session.document.song().draw(EMPTY_DRAW).slots()
}

fn press_all(reader: &mut UiDescriptionReader, keys: &str) {
    for key in keys.chars() {
        reader.press(Key::Character(key));
    }
}

/// The row's drawing, a line each.
fn drawn_lines(reader: &UiDescriptionReader) -> Vec<String> {
    let grid = reader.details().and_then(|page| page.grid.clone()).expect("the slots' drawing");
    grid.drawing.lines
}

/// A press on a slot, by its number from 1, on a line of the row's drawing.
fn click_slot(reader: &mut UiDescriptionReader, number: usize, line: u32, button: UiPointerButton) {
    press_slot(reader, (number, line), (button, UiClickCount::Single));
}

/// A press of a button on a slot, by its number from 1, on a line of the row's drawing, the first click or the second.
fn press_slot(
    reader: &mut UiDescriptionReader,
    (number, line): (usize, u32),
    (button, clicks): (UiPointerButton, UiClickCount),
) {
    let numbers = &drawn_lines(reader)[NUMBERS_LINE as usize];
    let at = numbers.find(&format!(" {number} ")).expect("the slot's number");
    let column = numbers[..=at].chars().count() as u32;
    let target = reader.details().and_then(|page| page.grid.as_ref()?.target).expect("a target");
    let cell = Some(UiGridCell::new(line, column));
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell }));
}

/// The draw's first three slots.
fn first_slots(reader: &UiDescriptionReader) -> Vec<Option<i64>> {
    slots(reader).into_iter().take(SLOTS_LOOKED_AT).collect()
}

/// The slot the cursor is in, from 0.
fn cursor_slot(reader: &UiDescriptionReader) -> usize {
    reader.window().session.navigation.trail().top().editor_place.step
}

#[test]
fn down_from_the_last_setting_goes_into_the_slots_and_up_comes_back() {
    let mut reader = in_slots();
    reader.press(Key::Down);
    assert!(is_in_slots(&reader), "there is no line under the slots");
    reader.press(Key::Up);
    assert!(!is_in_slots(&reader));
    let cursor = reader.window().page_cursor_place();
    let last = reader.field(MSG_DRAW_CONDITIONS_REDRAW_LABEL).and_then(|field| field.id().cloned());
    assert_eq!(cursor, last.map(Focus::Field), "Up goes to the last setting");
    let mut from_the_top = on_empty_draw();
    for _ in 0..DOWNS_TO_THE_SLOTS {
        from_the_top.press(Key::Down);
    }
    assert!(is_in_slots(&from_the_top), "Down alone reaches the slots from where the page opens");
}

#[test]
fn a_click_on_any_line_over_a_slot_puts_the_cursor_in_it_and_a_right_click_empties_it() {
    let mut reader = on_empty_draw();
    let (third, twelve) = (3, 12);
    let main = UiPointerButton::Main;
    for line in NUMBERS_LINE..=VALUES_LINE {
        let mut clicked = on_empty_draw();
        click_slot(&mut clicked, third, line, main);
        assert!(is_in_slots(&clicked), "line {line}");
        assert_eq!(cursor_slot(&clicked), third - 1, "line {line}");
    }
    click_slot(&mut reader, third, VALUES_LINE, main);
    press_all(&mut reader, "12");
    assert_eq!(slots(&reader)[third - 1], Some(twelve));
    click_slot(&mut reader, third, VALUES_LINE, UiPointerButton::Secondary);
    assert_eq!(slots(&reader)[third - 1], None, "a right click empties the slot");
}

#[test]
fn digits_and_a_minus_type_a_number_as_one_undo_step() {
    let mut reader = in_slots();
    let (twelve, seven, five) = (12, 7, 5);
    press_all(&mut reader, "-12");
    assert_eq!(slots(&reader)[0], Some(-twelve));
    let shown = (-twelve).to_string();
    assert!(drawn_lines(&reader)[VALUES_LINE as usize].contains(&shown), "the page shows it");
    reader.press(MINUS_KEY);
    assert_eq!(slots(&reader)[0], Some(twelve), "a minus after the digits turns the sign");
    reader.press(UNDO_KEY);
    assert_eq!(slots(&reader)[0], None, "one undo step");
    press_all(&mut reader, "7");
    reader.press(Key::Right);
    press_all(&mut reader, "5");
    assert_eq!(first_slots(&reader), [Some(seven), Some(five), None], "a move ends the number");
}

/// Two clicks on a slot ask its number in a box titled with the draw's limits, empty where the slot is.
#[test]
fn a_double_click_on_a_slot_asks_its_number_in_a_box() {
    let mut reader = on_empty_draw();
    let (third, twelve, nine) = (3, 12, 9);
    let ask = |reader: &mut UiDescriptionReader| {
        for clicks in [UiClickCount::Single, UiClickCount::Double] {
            press_slot(reader, (third, VALUES_LINE), (UiPointerButton::Main, clicks));
        }
    };
    ask(&mut reader);
    assert_eq!(reader.box_text(), Some(""), "an empty slot has no number");
    let title = reader.subwindow_title().unwrap_or_default();
    let limits = [MSG_DRAW_VALUE_MIN_LABEL, MSG_DRAW_VALUE_MAX_LABEL];
    for limit in limits.map(|label| reader.value(label).expect("the limit is shown")) {
        assert!(title.contains(limit), "{title} names {limit}");
    }
    assert!(reader.type_in_box(&twelve.to_string()));
    reader.press(Key::Enter);
    assert_eq!(slots(&reader)[third - 1], Some(twelve));
    ask(&mut reader);
    assert_eq!(reader.box_text(), Some(twelve.to_string().as_str()));
    assert!(reader.type_in_box(&nine.to_string()));
    reader.press(Key::Escape);
    assert_eq!(slots(&reader)[third - 1], Some(twelve), "ESC changes nothing");
}

#[test]
fn brackets_step_a_slot_and_bksp_empties_it() {
    let mut reader = in_slots();
    assert_eq!(slots(&reader)[0], None, "an empty slot is not 0");
    reader.press(STEP_UP_KEY);
    assert_eq!(slots(&reader)[0], Some(1), "an empty slot steps from 0, as an offset does");
    reader.press(STEP_DOWN_KEY);
    reader.press(STEP_DOWN_KEY);
    assert_eq!(slots(&reader)[0], Some(-1));
    reader.press(Key::Backspace);
    assert_eq!(slots(&reader)[0], None);
}

#[test]
fn a_slot_put_in_or_taken_out_changes_the_slots_setting_and_the_setting_the_row() {
    let mut reader = in_slots();
    let four = 4;
    press_all(&mut reader, "4");
    let count =
        |reader: &UiDescriptionReader| reader.value(MSG_DRAW_SLOTS_LABEL).map(str::to_string);
    let shown = |number: usize| Some(number.to_string());
    assert_eq!(count(&reader), shown(STARTING_SLOTS));
    reader.press(INSERT_STEP_KEY);
    let moved_on = [None, Some(four), None];
    assert_eq!(first_slots(&reader), moved_on, "an empty slot before the cursor's");
    assert_eq!(count(&reader), shown(STARTING_SLOTS + 1));
    reader.press(REMOVE_STEP_KEY);
    assert_eq!(slots(&reader)[0], Some(four));
    assert_eq!(count(&reader), shown(STARTING_SLOTS));
    assert!(reader.move_to(MSG_DRAW_SLOTS_LABEL), "the Slots setting is reached");
    reader.press(STEP_DOWN_KEY);
    let numbers = &drawn_lines(&reader)[NUMBERS_LINE as usize];
    let last = |number: usize| numbers.contains(&format!(" {number} "));
    assert!(last(STARTING_SLOTS - 1) && !last(STARTING_SLOTS), "the row has one less: {numbers}");
    assert_eq!(slots(&reader)[0], Some(four), "the numbers stay");
}

#[test]
fn a_number_stays_between_value_min_and_value_max_and_a_change_of_either_moves_those_past_it() {
    let mut reader = in_slots();
    press_all(&mut reader, "30");
    reader.press(Key::Right);
    press_all(&mut reader, "-30");
    let limit = |reader: &mut UiDescriptionReader, label: &str, key: Key, presses: usize| {
        assert!(reader.move_to(label), "{label} is reached");
        (0..presses).for_each(|_| {
            reader.press(key);
        });
    };
    let (presses_to_twenty, presses_to_none, twenty, thirty) = (79, 99, 20, 30);
    limit(&mut reader, MSG_DRAW_VALUE_MAX_LABEL, STEP_DOWN_KEY, presses_to_twenty);
    let highest = [Some(twenty), Some(-thirty), None];
    assert_eq!(first_slots(&reader), highest, "the highest is 20");
    limit(&mut reader, MSG_DRAW_VALUE_MIN_LABEL, STEP_UP_KEY, presses_to_none);
    assert_eq!(first_slots(&reader), [Some(twenty), Some(0), None], "the lowest is 0");
    let mut typed = reader;
    let (third, five) = (3, 5);
    click_slot(&mut typed, third, VALUES_LINE, UiPointerButton::Main);
    press_all(&mut typed, "25");
    let begun_again = [Some(twenty), Some(0), Some(five)];
    assert_eq!(first_slots(&typed), begun_again, "25 is past the highest: 5 starts a new number");
    typed.press(MINUS_KEY);
    assert_eq!(first_slots(&typed), begun_again, "no slot goes below 0");
}

#[test]
fn a_draw_has_from_one_slot_to_sixty_four_those_around_the_cursor_shown_where_not_all_fit() {
    let mut reader = in_slots();
    let nine = 9;
    for _ in 0..STARTING_SLOTS {
        reader.press(REMOVE_STEP_KEY);
    }
    assert_eq!(slots(&reader).len(), 1, "never fewer than one");
    for _ in 0..=MOST_SLOTS {
        reader.press(INSERT_STEP_KEY);
    }
    assert_eq!(slots(&reader).len(), MOST_SLOTS, "never more than sixty-four");
    reader.send(UiUserInput::Room(NARROW));
    reader.press(Key::End);
    let lines = drawn_lines(&reader);
    let numbers = &lines[NUMBERS_LINE as usize];
    assert!(numbers.contains(&MOST_SLOTS.to_string()), "End shows the last slot: {numbers}");
    let widest = lines.iter().map(|line| line.chars().count()).max();
    assert!(widest <= Some(usize::from(NARROW.columns)), "no line past the glass: {widest:?}");
    press_all(&mut reader, "9");
    assert_eq!(slots(&reader).last(), Some(&Some(nine)));
}
