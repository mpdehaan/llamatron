// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's steps edited by keys on its drawing, on the wizard's song: the cursor put in the drawing and
//! moved, every row of a box under the notes taking its kind's key as one undo step, a draw added to a note and
//! subtracted from it, a number typed digit by digit and asked in a box, a step put in and taken out, the play head on
//! the step playing, and C opening the window of a chord.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::Document;
use llamatron_drawing::drawn::Role;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES};
use llamatron_model::objects::choices::step_order::StepOrder;
use llamatron_model::objects::pattern::rows::DEFAULT_STEP_VELOCITY;
use llamatron_model::objects::pattern::STEP_ORDER;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::song::draw_settings::SLOTS;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{
    PageName, MSG_ACCENT_PATTERN_ROW_LABEL, MSG_AD_NOTE_PATTERN_ROW_LABEL,
    MSG_AD_VELOCITY_PATTERN_ROW_LABEL, MSG_DRAW_NOTES_SECTION_NAME,
    MSG_DRAW_VELOCITIES_SECTION_NAME, MSG_ENTRY_SIZE_LABEL, MSG_GROUPING_LABEL,
    MSG_HD_VELOCITY_PATTERN_ROW_LABEL, MSG_STEPS_SHORT_LABEL, MSG_TIME_SHORT_LABEL,
    MSG_TIMING_SECTION_NAME, MSG_VELOCITY_PATTERN_ROW_LABEL, MSG_VELOCITY_SECTION_NAME,
};
use llamatron_strings::marks::{MSG_REGISTER_ADDS, MSG_REGISTER_SUBTRACTS, MSG_TOGGLE_OFF};
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{
    melodic_pattern, on_pattern, on_pattern_on_clock, type_and_answer,
};
use super::tests::{ARRANGE_KEY, LIST_TITLES, MODE_KEYS, WAIT_STEP, WAIT_STEPS};
use crate::testing::constants::{
    INSERT_STEP_KEY, LISTEN_KEY, REMOVE_STEP_KEY, TEST_SCENE, TEST_TRACK, UNDO_KEY,
};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::kit_keys_tests::{kit, set_default_velocity, QUIETER};
use crate::window::legend_tests::step_count;
use crate::window::roll_keys_tests::{cursor_cell, roll_in_song, roll_on_clock, UiStepValue};
use crate::window::tests::roll_and_sound::TALL_ROOM;

/// The keys this file presses, each by what it does here.
const CHORD_KEY: Key = Key::Character('c');
const ENTER_KEY: Key = Key::Enter;
const SPACE_KEY: Key = Key::Space;
const MORE_KEY: Key = Key::Character(']');
const LESS_KEY: Key = Key::Character('[');
/// A number far past the end of any row's range either way.
const FAR_PAST: i64 = 1_000_000;
/// A number typed into a row, digit by digit, and its digits.
const TYPED: i64 = 12;
const TYPED_DIGITS: [Key; 2] = [Key::Character('1'), Key::Character('2')];
/// A number answered in a row's box.
const ANSWERED: i64 = 64;

/// The page of a melodic pattern, a box open under the notes and the cursor on the button that opened it.
pub(super) fn on_box_button(button: &str) -> UiDescriptionReader {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.click(button, UiClickCount::Single);
    assert_eq!(reader.open_box(), Some(button));
    reader
}

/// The buttons under the notes of that pattern, each of which opens a box.
fn box_buttons() -> Vec<String> {
    let reader = on_pattern(&melodic_pattern(&wizard_song()));
    let buttons = reader.details().into_iter().flat_map(|page| &page.box_buttons);
    buttons.map(|button| button.label.clone()).collect()
}

/// The page of a melodic pattern with the cursor on a row of the box Velocity, and the step it is on, which has a note.
pub(super) fn on_velocity_row(row: &str) -> (UiDescriptionReader, usize) {
    let mut reader = on_box_button(MSG_VELOCITY_SECTION_NAME);
    reader.move_to_grid_row(row);
    let step = cursor_cell(&reader).1;
    (reader, step)
}

fn on_velocity() -> (UiDescriptionReader, usize) {
    on_velocity_row(MSG_VELOCITY_PATTERN_ROW_LABEL)
}

#[track_caller]
fn velocity(reader: &UiDescriptionReader, step: usize) -> String {
    let shown = reader.pattern_grid().cell_text(MSG_VELOCITY_PATTERN_ROW_LABEL, step);
    shown.expect("the Velocity row shows the step")
}

fn press_all(reader: &mut UiDescriptionReader, keys: &[Key]) {
    for key in keys {
        reader.press(*key);
    }
}

/// The cursor moved to a row of the notes on screen that has no note, on its step; the cell.
fn move_to_empty_cell(reader: &mut UiDescriptionReader) -> (String, usize) {
    let notes = reader.pattern_grid().notes(Role::Note);
    let is_empty = |(row, _): &(String, u32)| notes.iter().all(|(on, ..)| on != row);
    let empty = reader.pattern_grid().rows().into_iter().find(is_empty);
    reader.move_to_grid_row(&empty.expect("a row with no note is on screen").0);
    cursor_cell(reader)
}

/// Whether a note starts on a cell.
fn has_note(reader: &UiDescriptionReader, (row, step): &(String, usize)) -> bool {
    let notes = reader.pattern_grid().notes(Role::Note);
    notes.iter().any(|(on, first, _)| (on, first) == (row, step))
}

#[test]
fn down_from_the_fields_over_the_notes_goes_into_them_where_right_moves_along_the_steps() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.click(MSG_STEPS_SHORT_LABEL, UiClickCount::Single);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_STEPS_SHORT_LABEL));
    reader.move_into_drawing();
    assert!(!reader.drawn_shapes(Role::Cursor).is_empty(), "the drawing's cursor is drawn");
    let (row, step) = cursor_cell(&reader);
    reader.arrow_to(Key::Right, (row.as_str(), step + 1));
}

/// The labels of the fields over the drawing shown, line by line.
fn field_labels(reader: &UiDescriptionReader) -> Vec<String> {
    let page = reader.details().expect("the pattern's page");
    page.column_fields().map(|field| field.label.clone()).collect()
}

/// One click on a field, the picker that it opens on a field of choices closed by ESC.
fn click_field(reader: &mut UiDescriptionReader, label: &str) {
    reader.click(label, UiClickCount::Single);
    if !reader.subwindow_rows().is_empty() {
        reader.press(Key::Escape);
    }
}

/// The page of each kind of drawing of a pattern, by what a person calls it, the cursor in the drawing.
fn on_every_drawing() -> Vec<(&'static str, UiDescriptionReader)> {
    vec![
        ("a melodic pattern's Roll", on_pattern(&melodic_pattern(&wizard_song()))),
        ("a drum voice's Roll", on_pattern(&drum_pattern(&wizard_song()))),
        ("the Kit", kit()),
    ]
}

/// On every drawing a click on each field over it puts the cursor on it, `]` steps Grouping, Bksp on Time copies the
/// song's, and ENTER on Steps asks the count of steps.
#[test]
fn the_fields_over_each_drawing_take_a_click_and_the_keys_that_edit_a_field() {
    for (drawing, mut reader) in on_every_drawing() {
        for label in &field_labels(&reader) {
            click_field(&mut reader, label);
            let name = reader.cursor_name();
            assert_eq!(name.as_deref(), Some(label.as_str()), "{label} clicked on {drawing}");
        }
        let shown = |reader: &UiDescriptionReader| {
            let field = reader.field(MSG_GROUPING_LABEL);
            (field.value_text.clone(), field.source_text.clone())
        };
        let before = shown(&reader);
        click_field(&mut reader, MSG_GROUPING_LABEL);
        reader.press(MORE_KEY);
        assert_ne!(shown(&reader), before, "] steps Grouping on {drawing}");
        click_field(&mut reader, MSG_TIME_SHORT_LABEL);
        let songs = reader.value(MSG_TIME_SHORT_LABEL).to_string();
        reader.press(MORE_KEY);
        let own = reader.value(MSG_TIME_SHORT_LABEL).to_string();
        assert_ne!(own, songs, "] steps Time on {drawing}");
        reader.press(Key::Backspace);
        let copied = reader.value(MSG_TIME_SHORT_LABEL).to_string();
        assert_eq!(copied, songs, "Bksp copies the song's Time on {drawing}");
        click_field(&mut reader, MSG_STEPS_SHORT_LABEL);
        reader.press(ENTER_KEY);
        assert!(reader.is_subwindow_open(), "ENTER on Steps asks the count on {drawing}");
        reader.press(Key::Escape);
    }
}

/// On every drawing Up from the drawing's top reaches the first field of the lowest line over it, and Down from there
/// goes back into the drawing.
#[test]
fn up_from_each_drawings_top_reaches_its_fields_and_down_goes_back() {
    let lowest = [MSG_ENTRY_SIZE_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_GROUPING_LABEL];
    for ((drawing, mut reader), lowest) in on_every_drawing().into_iter().zip(lowest) {
        let step = cursor_cell(&reader).1;
        reader.move_over_drawing();
        assert_eq!(reader.cursor_name().as_deref(), Some(lowest), "Up on {drawing}");
        let top = reader.pattern_grid().rows()[0].0.clone();
        reader.arrow_to(Key::Down, (top.as_str(), step));
        assert!(reader.is_cursor_in_drawing(), "Down from {lowest} on {drawing}");
    }
}

/// The key, of Space, `[` and `]`, that changes the cell of a row on the cursor's step, by its name: the cell shows the
/// change, and one undo takes it back.
#[track_caller]
fn take_key_on(reader: &mut UiDescriptionReader, row: &str) -> &'static str {
    reader.move_to_grid_row(row);
    let step = cursor_cell(reader).1;
    let cell = |reader: &UiDescriptionReader| reader.pattern_grid().cell_text(row, step);
    let (before, shown) = (reader.saved_set(), cell(reader));
    // A probability is at its highest at first, so the key that lowers a value comes before the one that raises it.
    for (name, key) in [("Space", SPACE_KEY), ("[", LESS_KEY), ("]", MORE_KEY)] {
        reader.press(key);
        if reader.is_subwindow_open() {
            reader.press(Key::Escape);
        }
        if reader.saved_set() != before {
            assert_ne!(cell(reader), shown, "{name} on {row}");
            reader.press(UNDO_KEY);
            assert_eq!(reader.saved_set(), before, "{name} on {row} is one undo step");
            return name;
        }
    }
    panic!("no key changes {row}");
}

/// On each row of each box Space turns what is on or off and `[` or `]` steps the rest, which the cell shows, as one undo
/// step.
#[test]
fn every_row_of_the_boxes_takes_space_or_its_step_key_as_one_undo_step() {
    let mut taken = BTreeSet::new();
    for button in box_buttons() {
        let mut reader = on_box_button(&button);
        reader.resize_glass(TALL_ROOM);
        let rows = reader.pattern_grid().box_rows();
        assert!(!rows.is_empty(), "{button} has rows");
        taken.extend(rows.iter().rev().map(|(row, _)| take_key_on(&mut reader, row)));
    }
    assert!(taken.len() > 1, "the boxes have rows of both kinds: {taken:?}");
}

/// What a step's use of a draw shows after each turn from blank.
const DRAW_TURNS: [&str; 3] = [MSG_REGISTER_ADDS, MSG_REGISTER_SUBTRACTS, MSG_TOGGLE_OFF];
/// How a person turns a cell three times: with Space, with slow clicks, and with quick ones, of which the page sends
/// each after the first as the second of two. None is a press of Space.
const WAYS_TO_TURN: [[Option<UiClickCount>; 3]; 3] = [
    [None; 3],
    [Some(UiClickCount::Single); 3],
    [Some(UiClickCount::Single), Some(UiClickCount::Double), Some(UiClickCount::Double)],
];

/// The button of a box, and the label of a row in it.
type UiBoxRow = (&'static str, &'static str);

/// The first row of the one box of the draws, and the last of the other.
const DRAW_ROWS: [UiBoxRow; 2] = [
    (MSG_DRAW_NOTES_SECTION_NAME, MSG_AD_NOTE_PATTERN_ROW_LABEL),
    (MSG_DRAW_VELOCITIES_SECTION_NAME, MSG_HD_VELOCITY_PATTERN_ROW_LABEL),
];

/// In a song whose draws have no numbers yet, Space or a click in either box of the draws turns a draw of a step to add,
/// then to subtract, then off.
#[test]
fn space_or_a_click_on_a_draw_of_a_step_adds_it_then_subtracts_it_then_turns_it_off() {
    for (button, row) in DRAW_ROWS {
        let mut reader = on_box_button(button);
        reader.move_to_grid_row(row);
        for way in WAYS_TO_TURN {
            assert_turned(&mut reader, row, &way);
        }
    }
}

/// Checks what a row's cell under the cursor shows after each turn.
#[track_caller]
fn assert_turned(reader: &mut UiDescriptionReader, row: &str, way: &[Option<UiClickCount>]) {
    let step = cursor_cell(reader).1;
    for (clicks, expected) in way.iter().zip(DRAW_TURNS) {
        match clicks {
            None => press_all(reader, &[SPACE_KEY]),
            Some(clicks) => reader.click_step(row, step, *clicks),
        }
        let shown = reader.pattern_grid().cell_text(row, step);
        assert_eq!(shown.as_deref(), Some(expected.trim()), "{row}, {way:?}");
    }
}

/// The number of the draw that the test's note uses, as many degrees as an octave of the song's scale has, and an
/// octave in half steps.
const DRAWN: i64 = 7;
const OCTAVE: i64 = 12;
/// A row of the draw, the key pressed on it, and how many half steps higher and how much louder the note then plays.
const DRAW_CASES: [(UiBoxRow, Key, (i64, i64)); 4] = [
    ((MSG_DRAW_NOTES_SECTION_NAME, MSG_AD_NOTE_PATTERN_ROW_LABEL), MORE_KEY, (OCTAVE, 0)),
    ((MSG_DRAW_NOTES_SECTION_NAME, MSG_AD_NOTE_PATTERN_ROW_LABEL), LESS_KEY, (-OCTAVE, 0)),
    ((MSG_DRAW_VELOCITIES_SECTION_NAME, MSG_AD_VELOCITY_PATTERN_ROW_LABEL), MORE_KEY, (0, DRAWN)),
    ((MSG_DRAW_VELOCITIES_SECTION_NAME, MSG_AD_VELOCITY_PATTERN_ROW_LABEL), LESS_KEY, (0, -DRAWN)),
];

/// The Roll of one note, in a song whose first draw has one number.
fn on_note_in_song_with_draw() -> UiDescriptionReader {
    let mut document = wizard_song();
    let song = document.current_song_name().to_string();
    document.change_set(|set| {
        let song = set.song_mut(&song).expect("the current song");
        let numbers = vec![Some(DRAWN)];
        song.change_draw(DRAW_NAMES[0], |draw| draw.set(&SLOTS, Some(numbers))).expect("the draw");
    });
    let note: UiStepValue = (0, PatternRowWords::DEGREE, Data::whole(1));
    roll_in_song(document, &TestClock::default(), &[note], |_| Ok(()))
}

/// A note set in a box of the draws to add a draw is heard with the draw's number added to its pitch or to its velocity,
/// and one set to subtract it with the number taken away.
#[test]
fn a_note_is_heard_with_its_draw_added_or_subtracted() {
    for ((button, row), key, (higher, louder)) in DRAW_CASES {
        let mut reader = on_note_in_song_with_draw();
        let plain = reader.listened_notes()[0];
        reader.click(button, UiClickCount::Single);
        reader.move_to_grid_row(row);
        reader.press(key);
        let drawn = reader.listened_notes()[0];
        let change = (drawn.number - plain.number, drawn.velocity - plain.velocity);
        assert_eq!(change, (higher, louder), "{key:?} on {row}");
    }
}

/// On a number's row, digits typed in turn make one number, one undo step; ENTER asks the number in a box, and the
/// number answered is written.
#[test]
fn a_number_is_typed_digit_by_digit_or_answered_in_its_box() {
    let (mut reader, step) = on_velocity();
    let before = reader.saved_set();
    press_all(&mut reader, &TYPED_DIGITS);
    assert_eq!(velocity(&reader, step), TYPED.to_string());
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "the number's digits are one undo step");
    reader.press(ENTER_KEY);
    type_and_answer(&mut reader, &ANSWERED.to_string());
    assert_eq!(velocity(&reader, step), ANSWERED.to_string());
}

/// OK in the box of a row of numbers, on what it opened on, leaves the set as it was, so that the next undo takes back
/// the edit made before.
#[test]
fn ok_with_nothing_changed_in_a_rows_box_leaves_the_last_edit_to_undo() {
    let (mut reader, _) = on_velocity_row(MSG_ACCENT_PATTERN_ROW_LABEL);
    let before = reader.saved_set();
    reader.press(SPACE_KEY);
    let edited = reader.saved_set();
    assert_ne!(edited, before, "the accent is turned");
    reader.move_to_grid_row(MSG_VELOCITY_PATTERN_ROW_LABEL);
    reader.press(ENTER_KEY);
    assert!(reader.is_subwindow_open(), "the number is asked");
    reader.press(ENTER_KEY);
    assert!(!reader.is_subwindow_open(), "the number is answered");
    assert_eq!(reader.saved_set(), edited);
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "one undo takes back the accent");
}

/// The cursor moved to another row of the box Velocity and back, which ends what was typed.
fn leave_and_return(reader: &mut UiDescriptionReader) {
    reader.move_to_grid_row(MSG_ACCENT_PATTERN_ROW_LABEL);
    reader.move_to_grid_row(MSG_VELOCITY_PATTERN_ROW_LABEL);
}

/// A number typed over one it begins with, 100 over 10, passes through the number that was there; it is one undo step of
/// its own, and leaves the step before it.
#[test]
fn a_number_typed_over_one_it_begins_with_leaves_the_undo_step_before_it() {
    let (first_number, over_it) = (10, 100);
    let type_number = |reader: &mut UiDescriptionReader, number: i64| {
        let digits: Vec<Key> = number.to_string().chars().map(Key::Character).collect();
        press_all(reader, &digits);
    };
    let (mut reader, step) = on_velocity();
    type_number(&mut reader, first_number);
    leave_and_return(&mut reader);
    type_number(&mut reader, over_it);
    assert_eq!(velocity(&reader, step), over_it.to_string());
    reader.press(UNDO_KEY);
    let left = velocity(&reader, step);
    assert_eq!(left, first_number.to_string(), "one undo takes back the last number alone");
}

/// A number answered in a row's box past either end of the row's range takes that end, with no refusal: a step on
/// out from it changes nothing more.
#[test]
fn a_number_answered_past_either_end_of_its_row_takes_that_end() {
    let (mut reader, step) = on_velocity();
    for (past, outward) in [(FAR_PAST, MORE_KEY), (-FAR_PAST, LESS_KEY)] {
        reader.press(ENTER_KEY);
        type_and_answer(&mut reader, &past.to_string());
        let is_refused = reader.status().is_some_and(|status| status.is_refusal);
        assert!(!is_refused, "{past} shows no refusal");
        let taken = velocity(&reader, step);
        assert_ne!(taken, past.to_string(), "{past} is limited to the row");
        reader.press(outward);
        assert_eq!(velocity(&reader, step), taken, "{past} took the end of the row's range");
    }
}

/// `]` on the velocity of a step whose file names none steps up from the velocity the step plays at, whatever the
/// song's Default velocity.
#[test]
fn stepping_a_velocity_the_file_does_not_name_starts_from_the_one_it_plays_at() {
    let (mut reader, step) = on_velocity();
    reader.press(Key::Backspace);
    set_default_velocity(&mut reader, QUIETER);
    let plays_at = velocity(&reader, step);
    assert_eq!(plays_at, DEFAULT_STEP_VELOCITY.to_string(), "the file names none");
    reader.press(MORE_KEY);
    assert_eq!(velocity(&reader, step), (DEFAULT_STEP_VELOCITY + 1).to_string());
}

/// Bksp on a note's velocity gives it the song's Default velocity of that moment, which the song's changed leaves as it
/// is.
#[test]
fn bksp_on_a_velocity_gives_the_note_the_songs_default_velocity() {
    let (mut reader, step) = on_velocity();
    press_all(&mut reader, &TYPED_DIGITS);
    set_default_velocity(&mut reader, QUIETER);
    let typed = velocity(&reader, step);
    assert_eq!(typed, TYPED.to_string(), "the song's changed leaves the note's");
    leave_and_return(&mut reader);
    reader.press(Key::Backspace);
    assert_eq!(velocity(&reader, step), QUIETER.to_string());
}

/// I puts a step in before the cursor's, and D takes the cursor's step out, in the notes of every kind of pattern and in
/// a box under them.
#[test]
fn insert_step_and_remove_step_change_the_patterns_count_of_steps() {
    let in_a_box = ("a box under the notes", on_velocity().0);
    for (place, mut reader) in on_every_drawing().into_iter().chain([in_a_box]) {
        let steps = step_count(&reader);
        reader.press(INSERT_STEP_KEY);
        assert_eq!(step_count(&reader), steps + 1, "Insert step on {place}");
        reader.press(REMOVE_STEP_KEY);
        assert_eq!(step_count(&reader), steps, "Remove step on {place}");
    }
}

/// A click on a button under the notes opens its box, in place of the one open, and a click on the button of the box
/// open closes it; the cursor is then on the button, where Backspace clears no step.
#[test]
fn a_click_on_a_button_under_the_notes_opens_or_closes_its_box() {
    let mut reader = on_box_button(MSG_VELOCITY_SECTION_NAME);
    let button = MSG_TIMING_SECTION_NAME;
    for expected in [Some(button), None] {
        reader.click(button, UiClickCount::Single);
        assert_eq!(reader.open_box(), expected);
        assert_eq!(reader.cursor_name().as_deref(), Some(button));
        let before = reader.saved_set();
        reader.press(Key::Backspace);
        assert_eq!(reader.saved_set(), before, "Backspace on a button clears nothing");
    }
}

/// L starts listening to the pattern and, while it plays, L stops it; Space meanwhile does only what it does on the
/// cell, here putting a note on an empty one, and the listening goes on (2561, 2568 A).
#[test]
fn l_starts_and_stops_listening_and_space_puts_a_note_meanwhile() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    let cell = move_to_empty_cell(&mut reader);
    assert!(!has_note(&reader, &cell), "an empty cell");
    reader.press(LISTEN_KEY);
    assert!(reader.window().is_playing(), "L starts listening");
    reader.press(SPACE_KEY);
    assert!(has_note(&reader, &cell), "Space puts a note on the empty cell");
    assert!(reader.window().is_playing(), "Space does not stop the listening");
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "L stops it");
}

/// While the pattern's Listen plays it, the notes and the box under them draw just as they do silent, nothing lighting
/// the step playing, and only the play head shows where play is, across the steps on screen.
#[test]
fn only_the_play_head_shows_the_step_playing() {
    let clock = TestClock::default();
    let mut reader = on_pattern_on_clock(&melodic_pattern(&wizard_song()), &clock);
    reader.click(MSG_VELOCITY_SECTION_NAME, UiClickCount::Single);
    let silent = reader.drawing().cloned();
    reader.press(LISTEN_KEY);
    let mut play_head = None;
    for _ in 0..WAIT_STEPS {
        play_head = reader.frame().play_head;
        if play_head.is_some() {
            break;
        }
        clock.advance(WAIT_STEP);
    }
    assert_eq!(reader.drawing().cloned(), silent, "nothing lights the step playing");
    let dot = play_head.expect("the play head while the pattern plays");
    assert!(reader.pattern_grid().step_at(dot).is_some(), "on the steps on screen");
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert_eq!(reader.frame().play_head, None, "Stop takes the play head away");
}

/// How many times the jumping play head is read, a frame's time apart, about eight steps of the pattern's Listen.
const FRAMES_READ: usize = 100;
/// Two readings one after the other.
const READINGS_SIDE_BY_SIDE: usize = 2;

/// A pattern in Brownian, which chooses each next step as it plays: while its Listen plays, the play head is on the step
/// playing, wherever the walk jumps, and sweeps forward across each step as it plays.
#[test]
fn the_play_head_follows_a_jumping_step_order_step_by_step() {
    let clock = TestClock::default();
    let note: UiStepValue = (0, PatternRowWords::DEGREE, Data::whole(1));
    let mut reader = roll_on_clock(&clock, &[note], |pattern| {
        Ok(pattern.set(&STEP_ORDER, Some(StepOrder::Brownian))?)
    });
    reader.press(LISTEN_KEY);
    let mut read = Vec::new();
    for _ in 0..FRAMES_READ {
        let play_head = reader.frame().play_head;
        if let Some((dot, heard)) = play_head.zip(reader.heard_step()) {
            let shown = reader.pattern_grid().step_at(dot);
            assert_eq!(shown, Some(heard), "the play head on the step playing");
            read.push((heard, dot));
        }
        clock.advance(WAIT_STEP);
    }
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert!(!read.is_empty(), "a play head while the pattern plays in Brownian");
    let steps: BTreeSet<usize> = read.iter().map(|(step, _)| *step).collect();
    assert!(steps.len() > 1, "it lands on the steps the walk plays: {steps:?}");
    let sweeps: Vec<f64> = read
        .windows(READINGS_SIDE_BY_SIDE)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1].1 - pair[0].1)
        .collect();
    assert!(sweeps.iter().any(|across| *across > 0.0), "it moves across a step as the step plays");
}

/// A click on a cell of every row of every box, the cursor on the box's button before, puts the cursor on that cell,
/// drawn where it was clicked, and the row's kind's key then edits it.
#[test]
fn a_click_on_a_cell_of_every_row_puts_the_cursor_there_to_edit() {
    let step = 1;
    for button in box_buttons() {
        let mut listing = on_box_button(&button);
        listing.resize_glass(TALL_ROOM);
        for (row, _) in listing.pattern_grid().box_rows() {
            let mut reader = on_box_button(&button);
            reader.resize_glass(TALL_ROOM);
            let before = reader.saved_set();
            reader.click_step(&row, step, UiClickCount::Single);
            if reader.is_subwindow_open() {
                // A row of choices' click opens its picker under the cell (3373 B), which ESC closes before the key.
                reader.press(Key::Escape);
            }
            assert_eq!(cursor_cell(&reader), (row.clone(), step), "the cursor is where clicked");
            if reader.saved_set() != before {
                // The steps taken through a cell's choices while the cursor is on it are one undo step.
                reader.press(UNDO_KEY);
            }
            take_key_on(&mut reader, &row);
        }
    }
}

/// A drum pattern of the wizard's song.
fn drum_pattern(document: &Document) -> String {
    let song = document.song();
    let drums =
        song.shown_tracks().into_iter().find(|track| track.is_drum()).map(|track| track.id());
    let names = patterns_for_track(document.scope(), drums.expect("the wizard's song has drums"));
    names.into_iter().next().expect("the drum track plays a pattern")
}

/// In the notes on a clip's page opened from Arrange every mode's Control key shows its mode and leaves the page shown,
/// and Ctrl+A goes back to Arrange.
#[test]
fn in_a_patterns_notes_the_control_keys_choose_modes_and_arrange() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    assert!(reader.is_cursor_in_drawing(), "in the notes");
    let place = |reader: &UiDescriptionReader| {
        reader.shown_place().map(|(kind, name)| (kind.to_string(), name.to_string()))
    };
    let opened = place(&reader);
    for (pressed, title) in MODE_KEYS.iter().zip(LIST_TITLES) {
        reader.press(*pressed);
        let list = reader.sidebar().map(|sidebar| sidebar.title.as_str());
        assert_eq!(list, Some(title), "{pressed:?}");
        assert_eq!(place(&reader), opened, "{pressed:?} leaves the clip's page shown");
    }
    reader.press(ARRANGE_KEY);
    assert!(reader.is_on_arrange(), "Ctrl+A goes back to Arrange");
}

/// C on an empty cell of a melodic pattern's Roll puts a note there and opens the Chord window, and the note stays as the
/// window closes; C on it again opens the window and puts nothing.
#[test]
fn c_opens_the_chord_under_the_cursor_and_puts_a_note_on_an_empty_cell() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.press(Key::Backspace);
    let cell = cursor_cell(&reader);
    assert!(!has_note(&reader, &cell), "an empty cell");
    reader.press(CHORD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PageName::CHORD));
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open(), "ESC closes the window");
    assert!(has_note(&reader, &cell), "the note stays");
    let put = reader.saved_set();
    reader.press(CHORD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PageName::CHORD), "again");
    assert_eq!(reader.saved_set(), put, "nothing is put");
}
