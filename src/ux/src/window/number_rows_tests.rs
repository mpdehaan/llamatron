// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number typed on a row of numbers, the same on every such row, a draw's slots, an Arp's offsets, the arpeggio and a
//! groove's cells: ENTER asks it in a box with the step's number in it, a number past the row's limits taking the
//! nearer; Space does nothing; and digits typed on the step give the number typed, whatever number was there, a minus
//! making it negative.

use llamatron_model::pages::own_editors::{HeldSteps, MINUS};
use llamatron_session::input::key::Key;
use llamatron_session::own_editor::EditorPage;

use crate::testing::constants::{INSERT_STEP_KEY, UNDO_KEY};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::arpeggio_editor_tests::on_arpeggio;
use crate::window::draw_slots_tests::in_slots;
use crate::window::groove_editor_tests::on_new_groove;
use crate::window::offsets_editor_tests::on_offsets;

/// The rows of numbers, each by what a person calls it, with a reader whose cursor is on the first step.
const NUMBER_ROWS: &[(&str, UiReaderOpening)] = &[
    ("a draw's slots", in_slots),
    ("an Arp's offsets", on_offsets),
    ("the arpeggio", on_arpeggio),
    ("a groove's amounts", on_new_groove),
];
/// A number that every row takes, one that is past every row's highest, and a text that is no number.
const TYPED: i64 = -7;
const PAST_THE_HIGHEST: i64 = 1000;
const NO_NUMBER: &str = "no number";
/// The keys that give a step -3, on which another number is then typed.
const MINUS_THREE: &[char] = &[MINUS, '3'];
/// The keys typed on a step of -3, and the number they give.
const TYPED_ON_MINUS_THREE: &[(&[char], i64)] =
    &[(&['5'], 5), (&[MINUS, '5'], -5), (&['5', MINUS], -5), (&['1', '2'], 12)];

/// The number of the first step of the row the cursor is in; none where it is blank.
fn first_number(reader: &UiDescriptionReader) -> Option<i64> {
    let window = reader.window();
    let edited = window.own_editor()?;
    let place = window.session.navigation.trail().top().editor_place;
    let page = EditorPage { document: &window.session.document, edited: &edited, place };
    match page.held()? {
        HeldSteps::Numbers(numbers) => *numbers.first()?,
        HeldSteps::Slots(slots) => *slots.values.first()?,
        HeldSteps::Amounts(held) => held.amounts.first().copied(),
        held => panic!("a row of numbers, not {held:?}"),
    }
}

fn press_all(reader: &mut UiDescriptionReader, keys: &[char]) {
    for key in keys {
        reader.press(Key::Character(*key));
    }
}

/// The number of the step asked by ENTER and answered with a text, the box closed by ENTER.
fn answer(reader: &mut UiDescriptionReader, row: &str, text: &str) {
    reader.press(Key::Enter);
    assert!(reader.type_in_box(text), "{row}: ENTER opens the box");
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "{row}: ENTER closes the box");
}

#[test]
fn enter_asks_a_steps_number_in_a_box_and_its_answer_is_one_undo_step() {
    for &(row, open) in NUMBER_ROWS {
        let mut reader = open();
        let before = first_number(&reader);
        reader.press(Key::Enter);
        let shown = before.map(|number| number.to_string()).unwrap_or_default();
        assert_eq!(reader.box_text(), Some(shown.as_str()), "{row}: its number is in the box");
        reader.press(Key::Enter);
        assert_eq!(first_number(&reader), before, "{row}: the box closed as it opened");
        assert!(!reader.window().session.status().is_refusal, "{row}: nothing is refused");
        answer(&mut reader, row, &TYPED.to_string());
        assert_eq!(first_number(&reader), Some(TYPED), "{row}");
        reader.press(UNDO_KEY);
        assert_eq!(first_number(&reader), before, "{row}: one undo step");
    }
}

#[test]
fn a_number_past_the_highest_takes_the_highest_and_a_text_that_is_none_is_refused() {
    for &(row, open) in NUMBER_ROWS {
        let mut reader = open();
        answer(&mut reader, row, &PAST_THE_HIGHEST.to_string());
        let highest = first_number(&reader);
        reader.press(Key::Character(']'));
        assert_eq!(first_number(&reader), highest, "{row}: it is the highest");
        answer(&mut reader, row, NO_NUMBER);
        assert!(reader.window().session.status().is_refusal, "{row}: no number is refused");
        assert_eq!(first_number(&reader), highest, "{row}: the number stays");
    }
}

#[test]
fn space_changes_no_number() {
    for &(row, open) in NUMBER_ROWS {
        let mut reader = open();
        let minus_three = -3;
        press_all(&mut reader, MINUS_THREE);
        reader.press(Key::Space);
        assert_eq!(first_number(&reader), Some(minus_three), "{row}");
        assert!(!reader.is_subwindow_open(), "{row}: Space opens nothing");
    }
}

#[test]
fn digits_typed_on_a_number_give_the_number_typed_whatever_its_sign_was() {
    for &(row, open) in NUMBER_ROWS {
        for &(typed, number) in TYPED_ON_MINUS_THREE {
            let mut reader = open();
            reader.press(INSERT_STEP_KEY);
            press_all(&mut reader, MINUS_THREE);
            // The cursor off the step and back, so that the digits begin a number.
            reader.press(Key::Right);
            reader.press(Key::Home);
            press_all(&mut reader, typed);
            assert_eq!(first_number(&reader), Some(number), "{row}: {typed:?} typed");
        }
    }
}
