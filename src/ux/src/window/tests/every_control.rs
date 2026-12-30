// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One control of each kind that a page's column shows (a gauge, a number, a choice, a switch, a text), used in each
//! way a person can use it: what it then shows, the undo steps made, and what undo gives back.

use llamatron_math::Rational;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::generators::arp::{
    MSG_AFTER_CHORD_NAME, MSG_AFTER_EACH_NOTE_NAME, MSG_OCTAVE_JUMP_LABEL, MSG_OCTAVE_RANGE_LABEL,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::{
    MSG_ACCENT_LABEL, MSG_DESCRIPTION_LABEL, MSG_MUTE_LABEL, MSG_NAME_LABEL,
    MSG_VELOCITY_PERCENT_LABEL,
};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;

use super::choose;
use super::import_midi::{STEP_DOWN, STEP_UP};
use crate::description::details::UiFieldControl;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::live_pages::reader_on_generator;
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::input::UiClickCount;

/// What a track's Accent and an Arp's Octave range are at first, the highest of each and a number between, and one past
/// either's highest.
const FIRST_ACCENT: i64 = 15;
const HIGHEST_ACCENT: i64 = 127;
const FIRST_OCTAVE_RANGE: i64 = 1;
const HIGHEST_OCTAVE_RANGE: i64 = 4;
const TYPED_OCTAVE_RANGE: i64 = 3;
/// A track's Velocity at first, a percentage from 0 to 200, and a twentieth of that range.
const FIRST_VELOCITY: i64 = 100;
const VELOCITY_STEP: i64 = 10;
const TYPED_NUMBER: i64 = 12;
const PAST_THE_HIGHEST: i64 = 999;
/// A drag along a gauge, as shares of its width: up, and up and back to where it began.
const DRAG_UP: [f64; 4] = [0.2, 0.4, 0.6, 0.6];
const DRAG_THERE_AND_BACK: [f64; 4] = [0.2, 0.6, 0.2, 0.2];
/// The first pattern of the tests' track, and a name typed for it.
mod test_names {
    pub(super) const PATTERN: &str = "stabs";
    pub(super) const TYPED_NAME: &str = "typed";
}
use test_names::{PATTERN, TYPED_NAME};
const TYPED_LINES: &str = "one line\nand another";
/// How often a control is given its first value back, the second time with nothing left to do.
const TIMES_GIVEN_BACK: usize = 2;

/// What a control shows.
#[derive(Clone, Copy, Debug)]
enum UiControlValue {
    Number(i64),
    Text(&'static str),
    On(bool),
    /// Another value than before, which is not said.
    Another,
}

/// What using a control does.
#[derive(Clone, Copy, Debug)]
enum UiOutcome {
    /// It shows a value, an undo step made for each change, and undo gives back what it showed.
    Shows(UiControlValue),
    /// It shows what it did, with no undo step made.
    ChangesNothing,
    /// The status refuses what was typed, and it shows what it did, with no undo step made.
    IsRefused,
}

/// A way a person uses a control, with the cursor on it, and what it does.
type UiWay = (&'static str, fn(&mut UiDescriptionReader, &str), UiOutcome);

/// A control: its page, its label, what it shows as the page opens, and the ways to use it.
struct UiUsedControl {
    open: UiReaderOpening,
    label: &'static str,
    first: UiControlValue,
    ways: &'static [UiWay],
}

/// The tests' track's page.
fn on_track() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let header = reader.track_header(TEST_TRACK).expect("Arrange shows the track");
    assert!(reader.click_place(&header, UiClickCount::Double), "the track's page opens");
    reader
}

/// The page of the clip of the tests' track in its first scene.
fn on_clip() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double), "the clip opens");
    reader
}

/// The song's settings.
fn on_song() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongSettings));
    reader
}

fn on_arp() -> UiDescriptionReader {
    reader_on_generator(generators::ARP)
}

fn type_digits(reader: &mut UiDescriptionReader, number: i64) {
    for digit in number.to_string().chars() {
        reader.press(Key::Character(digit));
    }
}

/// A text typed in the box open, answered by ENTER.
fn answer_box(reader: &mut UiDescriptionReader, text: &str) {
    assert!(reader.type_in_box(text), "a box is open");
    reader.press(Key::Enter);
}

/// A text typed in the box that ENTER opens on the control.
fn answer_enter(reader: &mut UiDescriptionReader, text: &str) {
    reader.press(Key::Enter);
    answer_box(reader, text);
}

/// The control clicked twice.
fn double_click(reader: &mut UiDescriptionReader, label: &str) {
    assert!(reader.click(label, UiClickCount::Double), "the page shows {label}");
}

/// The last of an Arp's Octave jump's choices, picked by the pointer in the list a click opens.
fn click_after_each_note(reader: &mut UiDescriptionReader, label: &str) {
    assert!(reader.click(label, UiClickCount::Single), "the page shows {label}");
    assert!(reader.click_subwindow_row(MSG_AFTER_EACH_NOTE_NAME), "a click opens the list");
}

const NUMBER_TYPED: UiOutcome = UiOutcome::Shows(UiControlValue::Number(TYPED_NUMBER));

const GAUGE: UiUsedControl = UiUsedControl {
    open: on_track,
    label: MSG_ACCENT_LABEL,
    first: UiControlValue::Number(FIRST_ACCENT),
    ways: &[
        (
            "] pressed",
            |reader, _| drop(reader.press(STEP_UP)),
            UiOutcome::Shows(UiControlValue::Number(FIRST_ACCENT + 1)),
        ),
        (
            "[ pressed",
            |reader, _| drop(reader.press(STEP_DOWN)),
            UiOutcome::Shows(UiControlValue::Number(FIRST_ACCENT - 1)),
        ),
        ("digits typed", |reader, _| type_digits(reader, TYPED_NUMBER), NUMBER_TYPED),
        (
            "a number typed in the box ENTER opens",
            |reader, _| answer_enter(reader, &TYPED_NUMBER.to_string()),
            NUMBER_TYPED,
        ),
        (
            "a number typed in the box a double click opens",
            |reader, label| {
                double_click(reader, label);
                answer_box(reader, &TYPED_NUMBER.to_string());
            },
            NUMBER_TYPED,
        ),
        (
            "a number past its highest typed",
            |reader, _| answer_enter(reader, &PAST_THE_HIGHEST.to_string()),
            UiOutcome::Shows(UiControlValue::Number(HIGHEST_ACCENT)),
        ),
        ("a word typed", |reader, _| answer_enter(reader, TYPED_NAME), UiOutcome::IsRefused),
        (
            "a box left with ESC",
            |reader, _| {
                reader.press(Key::Enter);
                reader.press(Key::Escape);
            },
            UiOutcome::ChangesNothing,
        ),
        (
            "a drag along it",
            |reader, label| assert!(reader.drag(label, &DRAG_UP)),
            UiOutcome::Shows(UiControlValue::Another),
        ),
        (
            "a drag there and back",
            |reader, label| assert!(reader.drag(label, &DRAG_THERE_AND_BACK)),
            UiOutcome::ChangesNothing,
        ),
        (
            "Bksp where it has its default",
            |reader, _| drop(reader.press(Key::Backspace)),
            UiOutcome::ChangesNothing,
        ),
    ],
};

/// A percentage whose setting declares no gauge of its own, a gauge too: `[` and `]` step a twentieth of its range.
const PERCENTAGE: UiUsedControl = UiUsedControl {
    open: on_track,
    label: MSG_VELOCITY_PERCENT_LABEL,
    first: UiControlValue::Number(FIRST_VELOCITY),
    ways: &[
        (
            "] pressed",
            |reader, _| drop(reader.press(STEP_UP)),
            UiOutcome::Shows(UiControlValue::Number(FIRST_VELOCITY + VELOCITY_STEP)),
        ),
        (
            "[ pressed",
            |reader, _| drop(reader.press(STEP_DOWN)),
            UiOutcome::Shows(UiControlValue::Number(FIRST_VELOCITY - VELOCITY_STEP)),
        ),
        (
            "a drag along it",
            |reader, label| assert!(reader.drag(label, &DRAG_UP)),
            UiOutcome::Shows(UiControlValue::Another),
        ),
    ],
};

const OCTAVE_RANGE_TYPED: UiOutcome = UiOutcome::Shows(UiControlValue::Number(TYPED_OCTAVE_RANGE));

const NUMBER: UiUsedControl = UiUsedControl {
    open: on_arp,
    label: MSG_OCTAVE_RANGE_LABEL,
    first: UiControlValue::Number(FIRST_OCTAVE_RANGE),
    ways: &[
        (
            "] pressed",
            |reader, _| drop(reader.press(STEP_UP)),
            UiOutcome::Shows(UiControlValue::Number(FIRST_OCTAVE_RANGE + 1)),
        ),
        (
            "[ pressed on its lowest",
            |reader, _| drop(reader.press(STEP_DOWN)),
            UiOutcome::ChangesNothing,
        ),
        ("a digit typed", |reader, _| type_digits(reader, TYPED_OCTAVE_RANGE), OCTAVE_RANGE_TYPED),
        (
            "a number typed in the box ENTER opens",
            |reader, _| answer_enter(reader, &TYPED_OCTAVE_RANGE.to_string()),
            OCTAVE_RANGE_TYPED,
        ),
        (
            "a number typed in the box a double click opens",
            |reader, label| {
                double_click(reader, label);
                answer_box(reader, &TYPED_OCTAVE_RANGE.to_string());
            },
            OCTAVE_RANGE_TYPED,
        ),
        (
            "a number past its highest typed",
            |reader, _| answer_enter(reader, &PAST_THE_HIGHEST.to_string()),
            UiOutcome::Shows(UiControlValue::Number(HIGHEST_OCTAVE_RANGE)),
        ),
        ("a word typed", |reader, _| answer_enter(reader, TYPED_NAME), UiOutcome::IsRefused),
    ],
};

const CHOICE: UiUsedControl = UiUsedControl {
    open: on_arp,
    label: MSG_OCTAVE_JUMP_LABEL,
    first: UiControlValue::Text(MSG_AFTER_CHORD_NAME),
    ways: &[
        (
            "] pressed",
            |reader, _| drop(reader.press(STEP_UP)),
            UiOutcome::Shows(UiControlValue::Text(MSG_AFTER_EACH_NOTE_NAME)),
        ),
        (
            "[ pressed on the first choice, which goes round to the last",
            |reader, _| drop(reader.press(STEP_DOWN)),
            UiOutcome::Shows(UiControlValue::Text(MSG_AFTER_EACH_NOTE_NAME)),
        ),
        (
            "a row clicked",
            click_after_each_note,
            UiOutcome::Shows(UiControlValue::Text(MSG_AFTER_EACH_NOTE_NAME)),
        ),
        (
            "a row chosen by keys",
            |reader, _| {
                for key in [Key::Enter, Key::Down, Key::Enter] {
                    reader.press(key);
                }
            },
            UiOutcome::Shows(UiControlValue::Text(MSG_AFTER_EACH_NOTE_NAME)),
        ),
        (
            "ENTER on the row the list opens on",
            |reader, _| {
                reader.press(Key::Enter);
                reader.press(Key::Enter);
            },
            UiOutcome::ChangesNothing,
        ),
    ],
};

const SWITCH: UiUsedControl = UiUsedControl {
    open: on_track,
    label: MSG_MUTE_LABEL,
    first: UiControlValue::On(false),
    ways: &[
        (
            "ENTER pressed",
            |reader, _| drop(reader.press(Key::Enter)),
            UiOutcome::Shows(UiControlValue::On(true)),
        ),
        (
            "Space pressed",
            |reader, _| drop(reader.press(Key::Space)),
            UiOutcome::Shows(UiControlValue::On(true)),
        ),
        (
            "its switch clicked, which follows the click with Toggle",
            |reader, label| {
                assert!(reader.click(label, UiClickCount::Single));
                reader.send(choose(Command::Toggle));
            },
            UiOutcome::Shows(UiControlValue::On(true)),
        ),
        (
            "its name clicked",
            |reader, label| assert!(reader.click(label, UiClickCount::Single)),
            UiOutcome::ChangesNothing,
        ),
    ],
};

const TEXT: UiUsedControl = UiUsedControl {
    open: on_clip,
    label: MSG_NAME_LABEL,
    first: UiControlValue::Text(PATTERN),
    ways: &[
        (
            "a text typed in the box ENTER opens",
            |reader, _| answer_enter(reader, TYPED_NAME),
            UiOutcome::Shows(UiControlValue::Text(TYPED_NAME)),
        ),
        (
            "a text typed in the box a double click opens",
            |reader, label| {
                double_click(reader, label);
                answer_box(reader, TYPED_NAME);
            },
            UiOutcome::Shows(UiControlValue::Text(TYPED_NAME)),
        ),
        (
            "a box left with ESC",
            |reader, _| {
                reader.press(Key::Enter);
                assert!(reader.type_in_box(TYPED_NAME));
                reader.press(Key::Escape);
            },
            UiOutcome::ChangesNothing,
        ),
    ],
};

/// A text of several lines, whose box ESC leaves with what was typed.
const LINES: UiUsedControl = UiUsedControl {
    open: on_song,
    label: MSG_DESCRIPTION_LABEL,
    first: UiControlValue::Text(MSG_NONE_SHOWN),
    ways: &[
        (
            "lines typed in the box ENTER opens",
            |reader, _| answer_enter(reader, TYPED_LINES),
            UiOutcome::Shows(UiControlValue::Text(TYPED_LINES)),
        ),
        (
            "a box typed in and left with ESC",
            |reader, _| {
                reader.press(Key::Enter);
                assert!(reader.type_in_box(TYPED_LINES), "ENTER opens a box");
                reader.press(Key::Escape);
            },
            UiOutcome::Shows(UiControlValue::Text(TYPED_LINES)),
        ),
    ],
};

/// What a control of a label shows: its value's text, and whether a switch is on.
fn shown(reader: &UiDescriptionReader, label: &str) -> (String, Option<bool>) {
    let field = reader.field(label).expect("the page shows the control");
    let is_on = match field.control {
        UiFieldControl::Toggle { is_on } => Some(is_on),
        _ => None,
    };
    (field.value_text.clone(), is_on)
}

fn assert_shows(reader: &UiDescriptionReader, label: &str, expected: UiControlValue, way: &str) {
    let (text, is_on) = shown(reader, label);
    let is_shown = match expected {
        UiControlValue::Number(number) => {
            let digits = text.trim_start_matches('+').trim_end_matches('%');
            Rational::parse_whole(digits) == Ok(number)
        }
        UiControlValue::Text(expected) => text == expected,
        UiControlValue::On(expected) => is_on == Some(expected),
        UiControlValue::Another => true,
    };
    assert!(is_shown, "{label}, {way}: shows {text:?} {is_on:?}, not {expected:?}");
}

fn undo_steps(reader: &UiDescriptionReader) -> u64 {
    reader.window().session.document.undo_step_count()
}

/// The control used in one way does what the way says, and one undo for each step made gives back what it showed.
fn assert_way_works(control: &UiUsedControl, (way, use_it, outcome): &UiWay) {
    let UiUsedControl { open, label, first, .. } = control;
    let mut reader = open();
    assert!(reader.move_to(label), "the arrows reach {label}");
    assert_shows(&reader, label, *first, "as the page opens");
    let (before, steps) = (shown(&reader, label), undo_steps(&reader));
    use_it(&mut reader, label);
    let is_refused = reader.status().is_some_and(|status| status.is_refusal);
    assert_eq!(is_refused, matches!(outcome, UiOutcome::IsRefused), "{label}, {way}: the status");
    let UiOutcome::Shows(expected) = outcome else {
        assert_eq!(shown(&reader, label), before, "{label}, {way}: changes nothing");
        assert_eq!(undo_steps(&reader), steps, "{label}, {way}: makes no undo step");
        return;
    };
    assert_shows(&reader, label, *expected, way);
    assert_ne!(shown(&reader, label), before, "{label}, {way}: changes what is shown");
    assert_eq!(undo_steps(&reader), steps + 1, "{label}, {way}: is one undo step");
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader, label), before, "{label}, {way}: undo gives it back");
}

#[test]
fn one_control_of_each_kind_answers_every_way_a_person_uses_it() {
    for control in [GAUGE, PERCENTAGE, NUMBER, CHOICE, SWITCH, TEXT, LINES] {
        for way in control.ways {
            assert_way_works(&control, way);
        }
    }
}

/// Bksp and a click with the secondary button each give a control changed its first value back, an undo step of its own,
/// and do nothing where it has that value already.
#[test]
fn bksp_and_a_secondary_click_give_each_kind_of_control_its_first_value_back() {
    let press_backspace: fn(&mut UiDescriptionReader, &str) =
        |reader, _| drop(reader.press(Key::Backspace));
    let click_secondary: fn(&mut UiDescriptionReader, &str) =
        |reader, label| assert!(reader.click_field_with_secondary(label));
    for UiUsedControl { open, label, first, ways } in [GAUGE, NUMBER, CHOICE, SWITCH, LINES] {
        let (way, change, _) = ways[0];
        for give_back in [press_backspace, click_secondary] {
            let mut reader = open();
            assert!(reader.move_to(label), "the arrows reach {label}");
            change(&mut reader, label);
            let (changed, steps) = (shown(&reader, label), undo_steps(&reader));
            for _ in 0..TIMES_GIVEN_BACK {
                give_back(&mut reader, label);
                assert_shows(&reader, label, first, way);
                assert_eq!(undo_steps(&reader), steps + 1, "{label}: one undo step");
            }
            reader.press(UNDO_KEY);
            assert_eq!(shown(&reader, label), changed, "{label}: undo gives the change back");
        }
    }
}
