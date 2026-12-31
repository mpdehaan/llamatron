// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll and a kit's grid by the mouse, as a person clicks and drags on their cells: a click on an empty cell
//! puts a note or a hit there as Space does, a click on one only moves the cursor, one dragged by its body moves and a
//! note dragged by its right edge stretches, as one undo step, leaving a note it passes over as it was; a press on an
//! empty cell of the roll and a drag draws a note as long as the drag.
//! In a box under the notes one click, wherever the cursor was, flips a toggle and opens a row of choices' picker under
//! its cell.

use core::time::Duration;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::TUNE;
use llamatron_document::Document;
use llamatron_drawing::drawn::{DotArea, Role};
use llamatron_math::Rational;
use llamatron_model::constants::tabs;
use llamatron_model::file::constants::file_format::{
    Accidental, ChordSymbol, DrawUse, GateModifier, PatternRowWords, DRAW_NOTE_ROWS,
};
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::rows::MAX_GATE;
use llamatron_model::objects::pattern::{ENTRY_SIZE, STEP_SIZE};
use llamatron_model::pages::pattern_rows::box_lines::BoxLine;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::prompts::Reply;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::PageName;
use llamatron_strings::text::errors::ERR_NOTHING_TO_SPLIT;
use llamatron_strings::text::marks::MSG_REGISTER_SUBTRACTS;

use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::testing::constants::{BORROWED_SCALES, REDO_KEY, UNDO_KEY};
use crate::testing::listened::UiSentNote;
use crate::testing::roll::{glass_of, UiShownNote};
use crate::testing::{box_areas, cell_dropdown, UiDescriptionReader};
use crate::window::drum_roll_tests::{self, HIT_BEAT, VOICED_BEAT};
use crate::window::input::{UiDragPhase, UiGlassRoom, UiModifiers, UiUserInput};
use crate::window::kit_keys_tests::{kit, lane_values, to_lane};
use crate::window::pattern_edits_tests::{down_into_drawing, press, set, type_and_answer};
use crate::window::pattern_keys_tests::{cursor_row, in_box};
use crate::window::roll_keys_tests::{cursor_cell, roll_of, roll_on_clock, roll_with, UiStepValue};
use crate::window::tests::roll_and_sound::{drawn, heard, TALL_ROOM};

const SPACE_KEY: Key = Key::Space;
const LISTEN_KEY: Key = Key::Character('l');
const CHORD_KEY: Key = Key::Character('c');
const SPLIT_KEY: Key = Key::Character('x');
const LONGER_KEY: Key = Key::Character(']');
const SHORTER_KEY: Key = Key::Character('[');
/// How long a pattern is listened to before a note is put.
const LISTENED: Duration = Duration::from_millis(100);
/// The steps of the tests' notes, counted from 1 as a person reads them: the first, those after it that the drags go to,
/// and the last of a quarter note put on the first with the step after the next.
const FIRST: usize = 1;
const SECOND: usize = 2;
const THIRD: usize = 3;
const FOURTH: usize = 4;
const SIXTH: usize = 6;
/// Entry sizes and a gate, of one step and of four on a pattern with steps of 1/16, and a step size.
const SIXTEENTH: Rational = Rational::from_lowest_terms(1, 16);
const QUARTER: Rational = Rational::from_lowest_terms(1, 4);
const HALF: Rational = Rational::from_lowest_terms(1, 2);
const QUARTER_STEPS: usize = 4;
/// The chord of a note that borrows a scale.
const TRIAD: &str = ChordSymbol::SCALE_TRIAD;

/// A value on a row of a step.
fn step_value(step: usize, row: &'static str, value: Data) -> UiStepValue {
    (step - FIRST, row, value)
}

/// What a step has to play a degree.
fn degree(step: usize, degree: i64) -> UiStepValue {
    step_value(step, PatternRowWords::DEGREE, Data::whole(degree))
}

/// What a step has for its note to last so long.
fn gate(step: usize, gate: Rational) -> UiStepValue {
    step_value(step, PatternRowWords::GATE, Data::fraction(gate))
}

/// What the first step has to play a chord, where it is one.
fn chord_on_first(chord: Option<&str>) -> Option<UiStepValue> {
    chord.map(|chord| step_value(FIRST, PatternRowWords::CHORD, Data::text(chord)))
}

/// The notes drawn, but for the others of their chords: each by its row, its first step and its last.
fn notes(reader: &UiDescriptionReader) -> Vec<UiShownNote> {
    reader.pattern_grid().notes(Role::Note).into_iter().collect()
}

/// A note as the drawing shows it.
fn note(row: &str, first: usize, last: usize) -> UiShownNote {
    (row.to_string(), first, last)
}

/// The row of the note drawn from a step.
#[track_caller]
fn row_of_note(reader: &UiDescriptionReader, step: usize) -> String {
    let shown = notes(reader);
    let found = shown.iter().find(|(_, first, _)| *first == step);
    found.unwrap_or_else(|| panic!("no note from step {step}: {shown:?}")).0.clone()
}

/// The row so many rows under another on screen, or over it by a number less than 0.
#[track_caller]
fn row_under(reader: &UiDescriptionReader, row: &str, rows: isize) -> String {
    let shown = reader.pattern_grid().rows();
    let at = shown.iter().position(|(name, _)| name == row).expect("the row is on screen");
    shown[at.checked_add_signed(rows).expect("a row over it")].0.clone()
}

/// Every note drawn, a chord's as one, by its first step and how many steps it lasts.
fn spans(reader: &UiDescriptionReader) -> Vec<(usize, usize)> {
    drawn(reader).into_keys().map(|(step, steps)| (step + FIRST, steps)).collect()
}

#[track_caller]
fn assert_undone(reader: &mut UiDescriptionReader, before: &str) {
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "one undo takes the whole press and drag back");
}

#[test]
fn a_click_on_an_empty_cell_puts_a_note_as_space_does_and_plays_it() {
    let (mut reader, mut by_key) = (roll_of(&[]), roll_of(&[]));
    let row = row_under(&reader, &cursor_cell(&reader).0, 1);
    by_key.arrow_to(Key::Down, (row.as_str(), FIRST));
    by_key.arrow_to(Key::Right, (row.as_str(), SECOND));
    by_key.press(SPACE_KEY);
    let before = reader.saved_set();
    reader.click_step(&row, SECOND, UiClickCount::Single);
    assert!(reader.is_heard(), "the note is heard");
    let put = reader.saved_set();
    assert_eq!(put, by_key.saved_set(), "the click puts the note Space puts");
    assert!(reader.is_cursor_in_drawing());
    assert_eq!(cursor_cell(&reader), (row.clone(), SECOND), "the cursor on the cell clicked");
    assert_undone(&mut reader, &before);
    reader.press(REDO_KEY);
    reader.click_step(&row, SECOND, UiClickCount::Single);
    assert_eq!(reader.saved_set(), put, "a click on a note leaves it");
    assert_eq!(notes(&reader), [note(&row, SECOND, SECOND)]);
}

/// While the pattern is listened to, a note put by a click or by Space leaves the listening playing, which plays the
/// note from its next time round, in place of hearing the note once (2937).
#[test]
fn a_note_put_while_listening_leaves_the_listening_playing() {
    let clock = TestClock::default();
    let mut reader = roll_on_clock(&clock, &[], |_| Ok(()));
    let row = cursor_cell(&reader).0;
    reader.press(LISTEN_KEY);
    clock.advance(LISTENED);
    let is_listening = |reader: &mut UiDescriptionReader| reader.frame().play_head.is_some();
    assert!(is_listening(&mut reader), "L listens to the pattern");
    reader.click_step(&row, SECOND, UiClickCount::Single);
    assert_eq!(notes(&reader), [note(&row, SECOND, SECOND)], "the click puts a note");
    assert!(is_listening(&mut reader), "the note put by a click leaves the listening playing");
    reader.press(SPACE_KEY);
    assert!(is_listening(&mut reader), "Space leaves the listening playing");
}

#[test]
fn a_note_dragged_by_its_body_moves_and_one_undo_takes_it_back() {
    let mut reader = roll_of(&[degree(FIRST, 1)]);
    let row = row_of_note(&reader, FIRST);
    let other = row_under(&reader, &row, 1);
    let before = reader.saved_set();
    reader.drag_steps((&row, FIRST), &[(&other, THIRD)]);
    assert_eq!(notes(&reader), [note(&other, THIRD, THIRD)], "it is where it was dropped");
    assert_undone(&mut reader, &before);
}

/// How many rows of the scale a note that borrows another is dragged down.
const ROWS_DRAGGED: usize = 3;

/// A note that borrows a scale goes to each row it is dragged to, and a chord that does to each row clicked on its
/// step, and it goes on borrowing the scale.
#[test]
fn a_note_that_borrows_a_scale_goes_to_the_row_it_is_dragged_to() {
    let chords = [None, Some(TRIAD)];
    let steps = BORROWED_SCALES.into_iter().flat_map(|kind| chords.map(|chord| (kind, chord)));
    for (kind, chord) in steps {
        let borrowed = step_value(FIRST, PatternRowWords::CHORD_SCALE, Data::text(kind));
        let values = [degree(FIRST, 1), borrowed].into_iter().chain(chord_on_first(chord));
        let mut reader = roll_of(&values.collect::<Vec<_>>());
        let named = |reader: &UiDescriptionReader| reader.saved_set().matches(kind).count();
        let before = named(&reader);
        let own = row_of_note(&reader, FIRST);
        // The scale's own rows, which are drawn whatever the pattern plays.
        let rows = reader.pattern_grid().scale_rows();
        for row in rows.iter().skip_while(|row| **row != own).skip(1).take(ROWS_DRAGGED) {
            match chord {
                None => reader.drag_steps((&row_of_note(&reader, FIRST), FIRST), &[(row, FIRST)]),
                Some(_) => reader.click_step(row, FIRST, UiClickCount::Single),
            }
            assert_eq!(&row_of_note(&reader, FIRST), row, "{kind}, its chord {chord:?}");
        }
        assert_eq!(named(&reader), before, "{kind} goes with the note");
    }
}

/// A note's degree and its sharp or flat.
type UiDegree = (i64, Option<&'static str>);
const FIRST_SHARP: UiDegree = (1, Some(Accidental::SHARP));
/// A glass of the rows and the steps the drags go over, and few more.
const NARROW_ROOM: UiGlassRoom = glass_of(14, 56);

/// A note of the first step dragged over rows: its degree, that of the note on the fourth step, where there is one, the
/// cells the pointer goes over, each by its step and how many rows its row is under the note's own, and the degree the
/// note then has.
#[derive(Debug)]
struct UiRowDragCase {
    from: UiDegree,
    beside: Option<UiDegree>,
    through: &'static [(usize, isize)],
    ends: UiDegree,
}

static ROW_DRAG_CASES: [UiRowDragCase; 9] = [
    // Off the row outside the scale that only the note itself uses, off it and back on, and across it.
    UiRowDragCase { from: FIRST_SHARP, beside: None, through: &[(FIRST, 1)], ends: (1, None) },
    UiRowDragCase { from: FIRST_SHARP, beside: None, through: &[(FIRST, -1)], ends: (2, None) },
    UiRowDragCase {
        from: FIRST_SHARP,
        beside: None,
        through: &[(FIRST, 1), (FIRST, 0)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: FIRST_SHARP,
        beside: None,
        through: &[(FIRST, -1), (FIRST, 0), (FIRST, 1)],
        ends: (1, None),
    },
    // Onto a row outside the scale that another note uses, and across it.
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FIRST, 1)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FIRST, 1), (FIRST, 2)],
        ends: (1, None),
    },
    // Over that other note, whose place it takes on the way, onto its row and across it.
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FOURTH, 0), (FOURTH, 1)],
        ends: FIRST_SHARP,
    },
    UiRowDragCase {
        from: (2, None),
        beside: Some(FIRST_SHARP),
        through: &[(FOURTH, 0), (FOURTH, 2)],
        ends: (1, None),
    },
    // From a row of the scale to another, the other notes of a chord leaving rows outside it.
    UiRowDragCase { from: (1, None), beside: None, through: &[(FIRST, -1)], ends: (2, None) },
];

/// What a step has to play a note of a degree with its sharp or flat.
fn degree_values(step: usize, (number, accidental): UiDegree) -> Vec<UiStepValue> {
    let sign = |sign| step_value(step, PatternRowWords::ACCIDENTAL, Data::text(sign));
    [degree(step, number)].into_iter().chain(accidental.map(sign)).collect()
}

/// What a step has to play a chord of a degree, or its note alone.
fn chord_values(step: usize, note: UiDegree, chord: Option<&str>) -> Vec<UiStepValue> {
    let chord = chord.map(|chord| step_value(step, PatternRowWords::CHORD, Data::text(chord)));
    degree_values(step, note).into_iter().chain(chord).collect()
}

/// The lines of the saved set that say which degree, sharp or flat and chord each step has.
fn saved_notes(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = [PatternRowWords::DEGREE, PatternRowWords::ACCIDENTAL, PatternRowWords::CHORD];
    let is_of = |line: &str| rows.iter().any(|row| line.split(':').next() == Some(*row));
    let lines = reader.saved_set().lines().map(|line| line.trim().to_string()).collect::<Vec<_>>();
    lines.into_iter().filter(|line| is_of(line)).collect()
}

/// A note, or a chord that has a note outside the scale, dragged onto a row outside the scale, off it or across it
/// ends on the row the pointer is let go on, with the degree and the sharp or flat of that row: the rows stay where
/// they were when the button went down until it is let go, whichever of them the notes still use. Let go, the Roll
/// shows a row for each note it plays.
#[test]
fn a_note_dragged_over_rows_outside_the_scale_ends_on_the_pointers_row() {
    // The last one's fifth is outside the scale on its first degree, whichever scale the pattern plays in.
    for chord in [None, Some(TRIAD), Some(ChordSymbol::DIMINISHED)] {
        for case in &ROW_DRAG_CASES {
            let what = (case, chord);
            let beside = |step: usize| {
                case.beside.into_iter().flat_map(move |note| degree_values(step, note))
            };
            let mut reader = roll_of(
                &chord_values(FIRST, case.from, chord)
                    .into_iter()
                    .chain(beside(FOURTH))
                    .collect::<Vec<_>>(),
            );
            reader.resize_glass(NARROW_ROOM);
            let own = row_of_note(&reader, FIRST);
            let mut through = Vec::new();
            for (step, under) in case.through {
                let cell = reader.step_cell((&row_under(&reader, &own, *under), *step));
                // The pointer moves on along each row it comes to.
                through.extend([cell, UiGridCell::new(cell.line, cell.column + 1)]);
            }
            let (step, under) = case.through.last().copied().expect("a cell to let go on");
            let end = row_under(&reader, &own, under);
            reader.drag_in_drawing(reader.step_cell((&own, FIRST)), &through);
            assert_eq!(row_of_note(&reader, step), end, "{what:?}: the pointer's row");
            let left = case.beside.filter(|_| step == FIRST);
            let left = left.into_iter().flat_map(|note| degree_values(FOURTH, note));
            let expected = chord_values(step, case.ends, chord).into_iter().chain(left);
            let expected = roll_of(&expected.collect::<Vec<_>>());
            assert_eq!(saved_notes(&reader), saved_notes(&expected), "{what:?}: the row's degree");
            reader.resize_glass(TALL_ROOM);
            let heard = heard(&mut reader);
            assert_eq!(drawn(&reader), heard, "{what:?}: every note on a row of its own");
        }
    }
}

/// A press and a drag that take the last note off a row outside the scale, each cell by its step and how many rows it is
/// under that one: the note dragged off it, a note drawn over it, and a note put on its step.
const LAST_NOTE_TAKEN: [[(usize, isize); 2]; 3] =
    [[(FOURTH, 0), (FOURTH, 1)], [(FIRST, 1), (FOURTH, 1)], [(FOURTH, 1); 2]];

/// The Roll's rows stay where they are from the button going down on it until it is let go, whatever the press and the
/// drag do to the notes; let go, a row outside the scale that no note uses is gone.
#[test]
fn the_rolls_rows_stay_where_they_are_until_the_button_is_let_go() {
    for [from, to] in LAST_NOTE_TAKEN {
        for is_dragged in [false, true] {
            let mut reader = roll_of(&degree_values(FOURTH, FIRST_SHARP));
            let own = row_of_note(&reader, FOURTH);
            let cell = |(step, under)| reader.step_cell((&row_under(&reader, &own, under), step));
            let (from_cell, to_cell) = (cell(from), cell(to));
            let through = if is_dragged { vec![to_cell] } else { Vec::new() };
            let before = reader.pattern_grid().rows();
            reader.carry_in_drawing(from_cell, &through);
            let what = format!("pressed on {from:?}, dragged {is_dragged} to {to:?}");
            assert_eq!(reader.pattern_grid().rows(), before, "{what}");
            reader.let_go();
            let after = reader.pattern_grid().rows();
            let is_shown = after.iter().any(|(name, _)| *name == own);
            assert!(!is_dragged || !is_shown, "{what}, let go: {own} in {after:?}");
        }
    }
}

/// A note dragged up or down is heard at its new pitch, with Audition notes on, and a note dragged sideways along its
/// own pitch is not (3530 A).
#[test]
fn a_note_dragged_to_a_new_pitch_is_heard_and_one_dragged_sideways_is_not() {
    let mut reader = roll_of(&[degree(FIRST, 1)]);
    let row = row_of_note(&reader, FIRST);
    let other = row_under(&reader, &row, 1);
    reader.drag_steps((&row, FIRST), &[(&row, THIRD)]);
    assert!(!reader.is_heard(), "a drag along its own pitch is silent");
    reader.drag_steps((&row, THIRD), &[(&other, THIRD)]);
    assert!(reader.is_heard(), "a drag to a new pitch is heard");
}

#[test]
fn a_note_passed_over_in_a_drag_is_left_as_it_was() {
    let mut reader = roll_of(&[degree(FIRST, 1), degree(SECOND, 1)]);
    let row = row_of_note(&reader, FIRST);
    reader.drag_steps((&row, FIRST), &[(&row, SECOND), (&row, THIRD)]);
    let (passed, dragged) = (note(&row, SECOND, SECOND), note(&row, THIRD, THIRD));
    assert_eq!(notes(&reader), [passed, dragged], "the note passed over, and the note dragged");
}

/// A press on an empty cell and a drag along its row draws a note from that cell to the step let go on, on the row
/// pressed though the pointer strays from it, the press and the drag one undo step.
#[test]
fn a_press_on_an_empty_cell_and_a_drag_draws_a_note_as_long_as_the_drag() {
    let mut reader = roll_of(&[]);
    let row = cursor_cell(&reader).0;
    let other = row_under(&reader, &row, 1);
    let before = reader.saved_set();
    reader.drag_steps((&row, FIRST), &[(&row, SECOND), (&other, THIRD)]);
    assert_eq!(notes(&reader), [note(&row, FIRST, THIRD)], "as long as the drag");
    assert_undone(&mut reader, &before);
}

/// With an Entry size that would reach the next note, a note drawn takes away only the notes the drag covers: a shorter
/// drag leaves the next note, a drag over it takes it, and a drag that comes back from it brings it back.
#[test]
fn a_note_drawn_by_a_drag_takes_away_only_the_notes_the_drag_covers() {
    let mut reader =
        roll_with(&[degree(FOURTH, 1)], |pattern| Ok(pattern.set(&ENTRY_SIZE, Some(QUARTER))?));
    let row = row_of_note(&reader, FOURTH);
    let before = reader.saved_set();
    for (through, expected) in [
        (vec![THIRD], vec![(FIRST, THIRD), (FOURTH, FOURTH)]),
        (vec![THIRD, FOURTH], vec![(FIRST, FOURTH)]),
        (vec![FOURTH, THIRD], vec![(FIRST, THIRD), (FOURTH, FOURTH)]),
    ] {
        let cells: Vec<_> = through.iter().map(|step| (row.as_str(), *step)).collect();
        reader.drag_steps((&row, FIRST), &cells);
        let expected: Vec<_> =
            expected.into_iter().map(|(first, last)| note(&row, first, last)).collect();
        assert_eq!(notes(&reader), expected, "a drag through {through:?}");
        assert_undone(&mut reader, &before);
    }
}

/// A press on another row of a chord's step and a drag gives the chord that row's pitch, as a click there does, and the
/// drag's length.
#[test]
fn a_drag_from_another_row_of_a_chord_moves_it_there_as_long_as_the_drag() {
    let mut reader = roll_of(&chord_values(FIRST, (1, None), Some(TRIAD)));
    let other = row_under(&reader, &row_of_note(&reader, FIRST), 1);
    let chord_notes =
        |reader: &UiDescriptionReader| reader.pattern_grid().notes(Role::ChordNote).len();
    let before = chord_notes(&reader);
    reader.drag_steps((&other, FIRST), &[(&other, THIRD)]);
    assert_eq!(notes(&reader), [note(&other, FIRST, THIRD)], "on the row pressed, and as long");
    assert_eq!(chord_notes(&reader), before, "still the chord");
}

/// A drag that ends on the cell pressed is a click, wherever it went between: the note stays the Entry size long, of
/// two steps here, with the cursor on that cell.
#[test]
fn a_drag_let_go_on_the_cell_pressed_leaves_the_note_the_entry_size_long() {
    let mut reader = drum_roll_tests::roll(VOICED_BEAT);
    let row = row_of_note(&reader, FIRST);
    for between in [THIRD, SIXTH] {
        reader.drag_steps((&row, THIRD), &[(&row, between), (&row, THIRD)]);
        assert!(notes(&reader).contains(&note(&row, THIRD, FOURTH)), "the Entry size");
        assert_eq!(cursor_cell(&reader), (row.clone(), THIRD), "the cursor on the cell pressed");
        reader.press(UNDO_KEY);
    }
}

/// A drum whose hit rings out on its own has no length to draw: a press on an empty cell and a drag puts its one step
/// long note and moves it.
#[test]
fn a_drag_from_an_empty_cell_of_a_drum_whose_hit_rings_out_moves_the_note_put() {
    let mut reader = drum_roll_tests::roll(HIT_BEAT);
    let row = row_of_note(&reader, FIRST);
    let mut expected = notes(&reader);
    reader.drag_steps((&row, SECOND), &[(&row, FOURTH)]);
    expected.push(note(&row, FOURTH, FOURTH));
    expected.sort();
    assert_eq!(notes(&reader), expected, "the note left the cell pressed for the one let go on");
}

#[test]
fn a_note_dragged_by_its_right_edge_ends_on_the_step_let_go() {
    let mut reader = roll_of(&[degree(FIRST, 1)]);
    let row = row_of_note(&reader, FIRST);
    reader.drag_right_edge((&row, FIRST), &[(&row, THIRD)]);
    assert_eq!(notes(&reader), [note(&row, FIRST, THIRD)], "stretched to the step let go on");
    reader.drag_right_edge((&row, THIRD), &[(&row, FIRST)]);
    assert_eq!(notes(&reader), [note(&row, FIRST, FIRST)], "shortened to its own step");
}

/// A glass with room for every step of the wizard's song's pattern.
const WIDE_ROOM: UiGlassRoom = glass_of(28, 840);

/// With Entry size 1/16, a note put on the pattern's first step and dragged by its right edge past the last step the
/// roll draws goes on growing as the pointer moves on past it, the roll scrolling along, as far as the pattern's last
/// step.
#[test]
fn a_note_on_the_first_step_dragged_past_the_steps_drawn_stretches_to_the_patterns_end() {
    let steps_shown = |reader: &UiDescriptionReader| {
        reader.pattern_grid().steps().last().map(|(step, _)| *step).expect("steps on screen")
    };
    let mut reader = roll_with(&[], |pattern| Ok(pattern.set(&ENTRY_SIZE, Some(SIXTEENTH))?));
    let row = cursor_cell(&reader).0;
    reader.click_step(&row, FIRST, UiClickCount::Single);
    let shown = steps_shown(&reader);
    reader.resize_glass(WIDE_ROOM);
    let steps = steps_shown(&reader);
    reader.resize_glass(NARROW_ROOM);
    assert!(steps_shown(&reader) < steps, "{shown} of {steps} steps on screen");
    let end = reader.right_edge((&row, steps_shown(&reader)));
    let past = (1..=steps as u32).map(|beyond| UiGridCell::new(end.line, end.column + beyond));
    reader.drag_in_drawing(reader.right_edge((&row, FIRST)), &past.collect::<Vec<_>>());
    reader.resize_glass(WIDE_ROOM);
    assert_eq!(notes(&reader), [note(&row, FIRST, steps)], "stretched to the pattern's last step");
}

/// The area of the one box the page's drawing draws in a role.
fn one_box(reader: &UiDescriptionReader, role: Role) -> DotArea {
    let areas = box_areas(reader.drawing().expect("the page's drawing"), role);
    assert_eq!(areas.len(), 1, "one box of {role:?}: {areas:?}");
    areas[0]
}

/// The roll's cursor is an outline wherever it is (3280 A): around the whole note a click put, a little outside it, and,
/// the note taken away by Bksp, around the same empty cell; no grip is drawn with the cursor, only the note's drag
/// handle, which the pointer shows.
#[test]
fn the_rolls_cursor_is_an_outline_around_a_note_and_around_an_empty_cell() {
    let mut reader = roll_of(&[]);
    let handles = |reader: &UiDescriptionReader| reader.drawn_shapes(Role::DragHandle).len();
    reader.click_step(&cursor_cell(&reader).0, SECOND, UiClickCount::Single);
    let note = one_box(&reader, Role::Note);
    let cursor = one_box(&reader, Role::Cursor);
    assert!(cursor.left < note.left && cursor.left + cursor.width > note.left + note.width);
    assert!(cursor.top < note.top && cursor.top + cursor.height > note.top + note.height);
    assert_eq!(handles(&reader), 1, "the note's one drag handle");
    reader.press(Key::Backspace);
    assert!(reader.drawn_shapes(Role::Note).is_empty(), "Bksp takes the note away");
    let empty = one_box(&reader, Role::Cursor);
    assert_eq!((empty.left, empty.top), (cursor.left, cursor.top), "around the same cell");
    assert_eq!(handles(&reader), 0, "no handle without a note");
}

/// How far after a note's last character the first one of the next step's cell is, past the line between them.
const TO_NEXT_CELL: u32 = 2;

/// A note's length is dragged from a little past its right edge, inside its drag area, a quarter step either side of
/// the edge (3288): pressed on the empty cell just after the note, at the character beside the edge, the drag
/// stretches the note rather than putting the cursor on the empty cell.
#[test]
fn a_note_dragged_from_just_past_its_right_edge_stretches_it() {
    let mut reader = roll_of(&[degree(FIRST, 1)]);
    let row = row_of_note(&reader, FIRST);
    let edge = reader.right_edge((&row, FIRST));
    let past = UiGridCell::new(edge.line, edge.column + TO_NEXT_CELL);
    reader.drag_through(past, &[(&row, THIRD)]);
    assert_eq!(notes(&reader), [note(&row, FIRST, THIRD)], "stretched from past its edge");
}

/// A note's right edge dragged over the next note stops on the step before it, as `]` does, the whole drag one undo
/// step; dragged back before the note's own start, the note stays inside its one step.
#[test]
fn a_note_dragged_by_its_right_edge_is_held_to_its_limits_as_one_undo_step() {
    let next = SIXTH;
    let mut reader = roll_of(&[degree(SECOND, 1), degree(next, 1)]);
    let row = row_of_note(&reader, SECOND);
    let next_note = note(&row, next, next);
    let before = reader.saved_set();
    reader.drag_right_edge((&row, SECOND), &[(&row, next + 1)]);
    let stretched = [note(&row, SECOND, next - 1), next_note.clone()];
    assert_eq!(notes(&reader), stretched, "to the step before the next note, which is as it was");
    reader.drag_right_edge((&row, next - 1), &[(&row, FIRST)]);
    assert_eq!(notes(&reader), [note(&row, SECOND, SECOND), next_note], "inside its one step");
    reader.press(UNDO_KEY);
    assert_eq!(notes(&reader), stretched, "each drag is one undo step");
    assert_undone(&mut reader, &before);
}

/// The later note's degree, on the row of the first or on another.
const SAME_ROW: i64 = 1;
const ANOTHER_ROW: i64 = 2;

/// The Roll of a note of four steps on the first step, or of a chord, with a note of a degree starting inside it, where
/// the first note's is 1, that lasts one step or its Gate.
fn overlapping_notes(
    chord: Option<&str>,
    later: i64,
    later_gate: Option<Rational>,
) -> UiDescriptionReader {
    let later_gate = later_gate.map(|length| gate(THIRD, length));
    let values = [degree(FIRST, 1), degree(THIRD, later), gate(FIRST, QUARTER)];
    let values = values.into_iter().chain(chord_on_first(chord)).chain(later_gate);
    let mut reader = roll_of(&values.collect::<Vec<_>>());
    reader.resize_glass(TALL_ROOM);
    reader
}

/// The notes of the first step, its chord's too, each by its row and its last step.
fn first_notes(reader: &UiDescriptionReader) -> Vec<(String, usize)> {
    let grid = reader.pattern_grid();
    let shown = [Role::Note, Role::ChordNote].into_iter().flat_map(|role| grid.notes(role));
    let on_first = shown.filter(|(_, first, _)| *first == FIRST);
    on_first.map(|(row, _, last)| (row, last)).collect()
}

/// A note's drawn right edge, on a row and its last step drawn there, dragged to another step: the first step's note
/// stays on it, ends on the step let go on, and one undo takes the drag back; a click on the edge changes nothing.
fn assert_stretched(mut reader: UiDescriptionReader, (row, last): (&str, usize), to: usize) {
    let what = (row, last, to);
    let (before, first) = (reader.saved_set(), row_of_note(&reader, FIRST));
    let edge = reader.right_edge((row, last));
    reader.click_drawing(edge, (UiPointerButton::Main, UiClickCount::Single));
    assert_eq!(reader.saved_set(), before, "{what:?}: a click on the edge changes nothing");
    reader.drag_right_edge((row, last), &[(row, to)]);
    assert_eq!(row_of_note(&reader, FIRST), first, "{what:?}: the note on its step");
    let ends = first_notes(&reader).into_iter().map(|(_, last)| last).max();
    assert_eq!(ends, Some(to), "{what:?}: ends on the step let go on");
    assert_undone(&mut reader, &before);
}

/// The steps an edge drawn on a step is dragged to: those before it, and one after it where the note can go on.
fn steps_to_drag_to(last: usize, can_go_on: bool) -> Vec<usize> {
    let mut steps = vec![FIRST, SECOND, SIXTH];
    steps.retain(|to| *to < last || (*to > last && can_go_on));
    steps
}

/// The right edge of a note that overlaps another is dragged where it is drawn, a chord's from any of its notes; a
/// note that ends where its pitch starts again goes no further.
#[test]
fn a_note_that_overlaps_another_is_stretched_from_its_drawn_right_edge() {
    let cases = [None, Some(TRIAD)].map(|chord| [(chord, SAME_ROW), (chord, ANOTHER_ROW)]);
    for (chord, later) in cases.concat() {
        let reader = overlapping_notes(chord, later, None);
        let later_row = row_of_note(&reader, THIRD);
        for (row, last) in first_notes(&reader) {
            let is_ended = later_row == row;
            assert_eq!(last, if is_ended { SECOND } else { FOURTH }, "{row} of {chord:?}");
            for to in steps_to_drag_to(last, !is_ended || chord.is_some()) {
                assert_stretched(overlapping_notes(chord, later, None), (&row, last), to);
            }
        }
    }
}

/// A note of the first step lengthened to a step, past the notes that start after it: the first step's Chord, the later
/// notes by their step and their degree where the first's is 1, the step its end is dragged to, and how many steps it
/// then lasts.
#[derive(Debug)]
struct UiLengtheningCase {
    chord: Option<&'static str>,
    later: &'static [(usize, i64)],
    to: usize,
    lasts: usize,
}

/// The steps of a pattern a note is lengthened in to its end.
const SHORT_PATTERN: usize = 8;

static LENGTHENING_CASES: [UiLengtheningCase; 6] = [
    // Past two notes of other pitches.
    UiLengtheningCase { chord: None, later: &[(3, 2), (4, 3)], to: 6, lasts: 6 },
    // Past a note of another pitch, to where its own starts again.
    UiLengtheningCase { chord: None, later: &[(3, 2), (5, 1)], to: 7, lasts: 4 },
    // To the pattern's end.
    UiLengtheningCase { chord: None, later: &[(2, 2)], to: 8, lasts: SHORT_PATTERN },
    // A chord past a note of a pitch it has none of.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(3, 2)], to: 6, lasts: 6 },
    // A chord past a note of one of its pitches, which ends that one alone.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(3, 3)], to: 6, lasts: 6 },
    // A chord to where the last of its pitches starts again.
    UiLengtheningCase { chord: Some(TRIAD), later: &[(3, 1), (4, 3), (5, 5)], to: 7, lasts: 4 },
];

/// The Roll of a pattern of so many steps of a length, a note or a chord one step long on its first, a note one step
/// long on each later step given with its degree, and other values.
fn short_notes(
    (steps, length): (usize, Rational),
    later: &[(usize, i64)],
    others: impl IntoIterator<Item = UiStepValue>,
) -> UiDescriptionReader {
    let later = later.iter().map(|(step, number)| degree(*step, *number));
    let values: Vec<UiStepValue> =
        [degree(FIRST, 1)].into_iter().chain(later).chain(others).collect();
    let mut reader = roll_with(&values, |pattern| {
        pattern.set_steps(steps as i128)?;
        Ok(pattern.set(&STEP_SIZE, Some(length))?)
    });
    reader.resize_glass(TALL_ROOM);
    reader
}

/// The right edge of the first step's note, one step long, dragged along its row to a step, the whole drag one undo step.
fn drag_first_edge(reader: &mut UiDescriptionReader, to: usize) {
    let (row, before) = (row_of_note(reader, FIRST), reader.saved_set());
    let through: Vec<_> = (SECOND..=to).map(|step| (row.as_str(), step)).collect();
    reader.drag_right_edge((&row, FIRST), &through);
    assert_undone(reader, &before);
    reader.press(REDO_KEY);
}

/// `]` pressed on the first step's note, one step long, once for each step to the one it is lengthened to.
fn press_to_lengthen(reader: &mut UiDescriptionReader, to: usize) {
    for _ in SECOND..=to {
        reader.press(LONGER_KEY);
    }
}

/// The right edge of a note dragged, and `]`, take the note on past later notes of other pitches, which stay as they
/// were, to the step let go on, or to where its own pitch starts again or the pattern ends; a chord goes on whole, each
/// of its notes ending where its pitch starts again. It is drawn as long as it is heard.
#[test]
fn a_note_is_lengthened_past_later_notes_of_other_pitches() {
    for case in &LENGTHENING_CASES {
        for lengthen in [drag_first_edge, press_to_lengthen] {
            let length = (SHORT_PATTERN, SIXTEENTH);
            let mut reader = short_notes(length, case.later, chord_on_first(case.chord));
            let later = |reader: &UiDescriptionReader| -> Vec<UiShownNote> {
                notes(reader).into_iter().filter(|(_, first, _)| *first > FIRST).collect()
            };
            let before = later(&reader);
            lengthen(&mut reader, case.to);
            assert_eq!(later(&reader), before, "{case:?}: the later notes");
            let longest = spans(&reader).into_iter().filter(|(first, _)| *first == FIRST).max();
            assert_eq!(longest, Some((FIRST, case.lasts)), "{case:?}");
            let heard = heard(&mut reader);
            assert_eq!(drawn(&reader), heard, "{case:?}: drawn as heard");
        }
    }
}

/// The steps of a half note that the longest gate, four whole notes, lasts, and that it lasts dotted.
const LONGEST_STEPS: usize = 8;
const LONGEST_DOTTED_STEPS: usize = 12;
/// A note of another pitch on the second step, which the longest note goes on over.
const LATER_NOTE: &[(usize, i64)] = &[(SECOND, ANOTHER_ROW)];

/// A note lengthened past a later one lasts no longer than the longest gate, four whole notes: eight steps of a half.
#[test]
fn a_note_lengthened_past_a_later_one_stops_at_the_longest_gate() {
    for lengthen in [drag_first_edge, press_to_lengthen] {
        let mut reader = short_notes((LONGEST_DOTTED_STEPS, HALF), LATER_NOTE, None);
        lengthen(&mut reader, LONGEST_DOTTED_STEPS);
        assert_eq!(spans(&reader), [(FIRST, LONGEST_STEPS), (SECOND, 1)], "four whole notes");
    }
}

/// The Roll of a note on the first step that the longest gate, dotted, makes last to the pattern's end, with the notes
/// given after it.
fn longest_note(later: &[(usize, i64)]) -> UiDescriptionReader {
    let gate = step_value(FIRST, PatternRowWords::GATE, Data::whole(MAX_GATE));
    let dot = step_value(FIRST, PatternRowWords::DOT, Data::text(GateModifier::DOTTED));
    short_notes((LONGEST_DOTTED_STEPS, HALF), later, [gate, dot])
}

/// A note that lasts longer than the longest gate, which the longest gate dotted makes it, is shortened a step at a
/// time by `[`, and by its right edge to any step.
#[test]
fn a_note_longer_than_the_longest_gate_is_shortened_to_any_step() {
    let mut by_key = longest_note(LATER_NOTE);
    let after = |lasts: usize| [(FIRST, lasts), (SECOND, 1)];
    assert_eq!(spans(&by_key), after(LONGEST_DOTTED_STEPS), "six whole notes");
    for lasts in (1..LONGEST_DOTTED_STEPS).rev() {
        by_key.press(SHORTER_KEY);
        let said = by_key.status().map(|status| status.text.as_str()).unwrap_or_default();
        assert_eq!(said, "", "{lasts} steps are not refused");
        assert_eq!(spans(&by_key), after(lasts), "a step shorter");
        let mut by_edge = longest_note(LATER_NOTE);
        let row = row_of_note(&by_edge, FIRST);
        by_edge.drag_right_edge((&row, LONGEST_DOTTED_STEPS), &[(&row, lasts)]);
        assert_eq!(spans(&by_edge), after(lasts), "by its right edge");
    }
}

/// A note that lasts longer than the longest gate is split at any step no note starts on, and a click that puts a note
/// inside it ends it there, whatever length is left on either side.
#[test]
fn a_note_longer_than_the_longest_gate_is_split_or_ended_at_any_step() {
    for at in THIRD..=LONGEST_DOTTED_STEPS {
        let mut split = longest_note(LATER_NOTE);
        let row = row_of_note(&split, FIRST);
        split.click_step(&row, at, UiClickCount::Single);
        split.press(SPLIT_KEY);
        let (before, left) = (at - FIRST, LONGEST_DOTTED_STEPS + 1 - at);
        assert_eq!(spans(&split), [(FIRST, before), (SECOND, 1), (at, left)], "split");
        let mut ended = longest_note(&[]);
        ended.click_step(&row_under(&ended, &row, -1), at, UiClickCount::Single);
        assert_eq!(spans(&ended)[0], (FIRST, before), "ended by a note put on step {at}");
    }
}

/// A click that puts a note inside one lengthened past it ends the earlier note where the new one starts.
#[test]
fn a_click_that_puts_a_note_ends_the_one_lengthened_over_its_step() {
    let mut reader = short_notes((SHORT_PATTERN, SIXTEENTH), &[(FOURTH, ANOTHER_ROW)], None);
    drag_first_edge(&mut reader, SIXTH);
    let above = row_under(&reader, &row_of_note(&reader, FIRST), -1);
    reader.click_step(&above, THIRD, UiClickCount::Single);
    let ended = [(FIRST, 2), (THIRD, 1), (FOURTH, 1)];
    assert_eq!(spans(&reader), ended, "it ends there");
    assert_eq!(heard(&mut reader), drawn(&reader), "as it is heard");
}

/// What a note of four steps on the first step is made long by.
#[derive(Clone, Copy, Debug)]
enum UiLengthenedBy {
    Ties,
    Gate,
}

/// A note of one step drawn on the third step over a note of four on the first, with a note of another pitch on the
/// second step or without: every note then drawn, by its step and how many steps it lasts.
type UiDrawnOverCase = (UiLengthenedBy, bool, &'static [(usize, usize)]);

static DRAWN_OVER_CASES: [UiDrawnOverCase; 3] = [
    // Split, the rest going on after the note drawn.
    (UiLengthenedBy::Ties, false, &[(FIRST, 2), (THIRD, 1), (FOURTH, 1)]),
    // Ended where the note drawn starts.
    (UiLengthenedBy::Gate, false, &[(FIRST, 2), (THIRD, 1)]),
    // Sounding on under both, the note between having started since.
    (UiLengthenedBy::Gate, true, &[(FIRST, QUARTER_STEPS), (SECOND, 1), (THIRD, 1)]),
];

/// A note drawn inside another splits one that ties make long, ends one its Gate makes long, and leaves one sounding on
/// where a note between the two has started; and a note drawn over the start of another, on any row, takes it away.
#[test]
fn a_note_drawn_inside_another_splits_it_ends_it_or_sounds_over_it() {
    for (lengthened_by, has_note_between, expected) in DRAWN_OVER_CASES {
        let tie = |step| step_value(step, PatternRowWords::TIE, Data::Bool(true));
        let length: Vec<UiStepValue> = match lengthened_by {
            UiLengthenedBy::Ties => (SECOND..=QUARTER_STEPS).map(tie).collect(),
            UiLengthenedBy::Gate => vec![gate(FIRST, QUARTER)],
        };
        let between = has_note_between.then(|| degree(SECOND, ANOTHER_ROW));
        let values: Vec<UiStepValue> =
            [degree(FIRST, 1)].into_iter().chain(length).chain(between).collect();
        let mut reader = roll_of(&values);
        let above = row_under(&reader, &row_of_note(&reader, FIRST), -1);
        reader.click_step(&above, THIRD, UiClickCount::Single);
        assert_eq!(spans(&reader), expected, "{lengthened_by:?}, {has_note_between}");
    }
    let mut reader = roll_of(&[degree(THIRD, ANOTHER_ROW)]);
    let above = row_under(&reader, &row_of_note(&reader, THIRD), -1);
    reader.drag_steps((&above, FIRST), &[(&above, FOURTH)]);
    assert_eq!(notes(&reader), [note(&above, FIRST, FOURTH)], "the later note is taken away");
}

/// A click on a note where it sounds on under a later one puts the cursor on the note and puts none; Chord and Split are
/// then the note's under the cursor. Where the later note starts, the note is not split.
#[test]
fn a_click_on_a_note_that_sounds_on_under_a_later_one_puts_the_cursor_on_it() {
    let mut reader = overlapping_notes(None, ANOTHER_ROW, Some(QUARTER));
    let (first, later) = (row_of_note(&reader, FIRST), row_of_note(&reader, THIRD));
    let before = reader.saved_set();
    reader.click_step(&first, FOURTH, UiClickCount::Single);
    assert_eq!(cursor_cell(&reader), (first.clone(), FOURTH), "the cursor on the cell clicked");
    reader.press(CHORD_KEY);
    assert_eq!(reader.subwindow_title(), Some(PageName::CHORD), "its window");
    reader.press(Key::Escape);
    assert_eq!(reader.saved_set(), before, "neither puts a note");
    reader.click_step(&first, THIRD, UiClickCount::Single);
    reader.press(SPLIT_KEY);
    assert_eq!(reader.saved_set(), before, "not split where the later note starts");
    let said = reader.status().map(|status| status.text.as_str());
    assert_eq!(said, Some(ERR_NOTHING_TO_SPLIT));
    reader.click_step(&first, FOURTH, UiClickCount::Single);
    reader.press(SPLIT_KEY);
    let mut split =
        [note(&first, FIRST, THIRD), note(&first, FOURTH, FOURTH), note(&later, THIRD, SIXTH)];
    split.sort();
    assert_eq!(notes(&reader), split, "split under the cursor, the later note as it was");
}

/// The hollow bar of a chord whose root plays an octave higher ends the bar before it on its row, and a click there
/// puts the cursor on the chord, though the earlier note sounds on.
#[test]
fn a_click_on_a_chords_hollow_bar_puts_the_cursor_on_the_chord() {
    let mut reader = roll_of(&[
        degree(FIRST, 1),
        degree(THIRD, 1),
        step_value(THIRD, PatternRowWords::CHORD, Data::text(TRIAD)),
        step_value(THIRD, PatternRowWords::INVERSION, Data::whole(1)),
        gate(FIRST, QUARTER),
    ]);
    let row = row_of_note(&reader, FIRST);
    let shown = |reader: &UiDescriptionReader, role| reader.pattern_grid().notes(role).into_iter();
    assert!(notes(&reader).contains(&note(&row, FIRST, SECOND)), "it ends the bar before it");
    assert_eq!(shown(&reader, Role::HollowNote).next(), Some(note(&row, THIRD, THIRD)));
    let before = reader.saved_set();
    reader.click_step(&row, THIRD, UiClickCount::Single);
    assert_eq!(reader.saved_set(), before, "a click puts no note");
    reader.press(Key::Backspace);
    let left: Vec<UiShownNote> = [Role::Note, Role::ChordNote, Role::HollowNote]
        .into_iter()
        .flat_map(|role| shown(&reader, role))
        .collect();
    assert_eq!(left, [note(&row, FIRST, FOURTH)], "Bksp takes the chord and leaves the note");
}

/// Notes of a line that glide into one another go on doing so, with no gap between them, whatever is dragged or put
/// beside them: a note's right edge dragged over the next note to where its own pitch starts again, a note pressed, one
/// dragged to the step after the line, and one put there.
#[test]
fn a_glided_line_goes_on_gliding_whatever_is_dragged_beside_it() {
    let glide = |step| step_value(step, PatternRowWords::GLIDE, Data::Bool(true));
    let mut reader = roll_of(&[
        degree(FIRST, 1),
        degree(SECOND, ANOTHER_ROW),
        degree(THIRD, 1),
        glide(FIRST),
        glide(SECOND),
        degree(SIXTH, 1),
    ]);
    let sent = |reader: &mut UiDescriptionReader| reader.listened_notes()[..THIRD].to_vec();
    let before = sent(&mut reader);
    let runs_on = |(note, next): (&UiSentNote, &UiSentNote)| note.end > next.start;
    assert!(before.iter().zip(&before[1..]).all(runs_on), "each runs on into the next: {before:?}");
    let (row, other) = (row_of_note(&reader, FIRST), row_of_note(&reader, SECOND));
    reader.drag_right_edge((&row, FIRST), &[(&row, SIXTH)]);
    let longer = sent(&mut reader);
    assert_eq!(longer[0].end, longer[THIRD - 1].start, "dragged on to where its pitch starts");
    assert_eq!(longer[1..], before[1..], "over the second, which glides on as it did");
    reader.press(UNDO_KEY);
    reader.click_step(&other, SECOND, UiClickCount::Single);
    assert_eq!(sent(&mut reader), before, "the second note pressed");
    reader.drag_steps((&row, SIXTH), &[(&row, FOURTH)]);
    assert_eq!(row_of_note(&reader, FOURTH), row, "a note dragged beside the line");
    assert_eq!(sent(&mut reader), before, "beside a note dragged there");
    reader.click_step(&row, FOURTH, UiClickCount::Single);
    reader.press(Key::Backspace);
    reader.click_step(&other, FOURTH, UiClickCount::Single);
    assert_eq!(row_of_note(&reader, FOURTH), other, "a note put beside the line");
    assert_eq!(sent(&mut reader), before, "beside a note put there");
}

/// A click on an empty cell of a kit's drum puts a hit there as Space does, one on a hit leaves it, and a hit dragged
/// goes to the drum and the step it is let go on with its velocity, its accent and its probability, passing over
/// another hit; each is one undo step.
#[test]
fn a_click_on_a_kits_drum_puts_a_hit_as_space_does_and_a_drag_moves_it() {
    let (mut reader, mut by_key) = (kit(), kit());
    let (row, step) = cursor_cell(&reader);
    let above = row_under(&reader, &row, -1);
    by_key.arrow_to(Key::Up, (above.as_str(), step));
    by_key.arrow_to(Key::Right, (above.as_str(), SECOND));
    by_key.press(SPACE_KEY);
    let before = reader.saved_set();
    reader.click_step(&above, SECOND, UiClickCount::Single);
    let put = reader.saved_set();
    assert_eq!(put, by_key.saved_set(), "the click puts the hit Space puts");
    assert_undone(&mut reader, &before);
    reader.press(REDO_KEY);
    reader.click_step(&above, SECOND, UiClickCount::Single);
    assert_eq!(reader.saved_set(), put, "a click on a hit leaves it");
    let velocity = KitLane::Velocity.label();
    reader.click_step(KitLane::Accent.label(), SECOND, UiClickCount::Single);
    reader.arrow_to(Key::Up, (velocity, SECOND));
    reader.press(SHORTER_KEY);
    let hit = lane_values(&reader, SECOND);
    assert_ne!(hit, lane_values(&by_key, SECOND), "a quieter hit with an accent");
    reader.click_step(&row, THIRD, UiClickCount::Single);
    let before = reader.saved_set();
    reader.drag_steps((&above, SECOND), &[(&row, THIRD), (&row, FOURTH)]);
    let expected = [note(&row, THIRD, THIRD), note(&row, FOURTH, FOURTH)];
    assert_eq!(notes(&reader), expected, "the hit passed over, and the hit dragged");
    assert_eq!(cursor_cell(&reader), (row, FOURTH), "the cursor goes with it");
    assert_eq!(lane_values(&reader, FOURTH), hit, "its velocity, accent and probability");
    assert_undone(&mut reader, &before);
}

#[test]
fn a_secondary_click_on_a_note_takes_it_away_as_bksp_does() {
    let mut reader = roll_of(&[degree(FIRST, 1)]);
    let row = row_of_note(&reader, FIRST);
    reader.click_step_with_secondary(&row, FIRST);
    assert_eq!(notes(&reader), [], "the secondary click takes the note away");
}

/// The target of the page's drawing.
fn drawing(window: &mut UiWindow) -> UiTargetId {
    let _ = window.description();
    let grid = window.live_page().and_then(|page| page.grid);
    grid.and_then(|grid| grid.target).expect("the page's drawing")
}

/// Every character of the page's drawing, line by line.
fn drawn_cells(window: &UiWindow) -> Vec<UiGridCell> {
    let grid = window.live_page().and_then(|page| page.grid).expect("the page's drawing");
    (0..)
        .zip(&grid.drawing.lines)
        .flat_map(|(line, text)| {
            (0..text.chars().count() as u32).map(move |column| UiGridCell::new(line, column))
        })
        .collect()
}

/// A press of a button on a character of a target.
fn pressed_by(
    target: UiTargetId,
    cell: UiGridCell,
    button: UiPointerButton,
    clicks: UiClickCount,
) -> UiUserInput {
    UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: Some(cell) })
}

/// The target and the character of a row's cell on a step, in the box open under the notes.
fn step_cell(window: &mut UiWindow, row: &str, step: usize) -> (UiTargetId, UiGridCell) {
    let target = drawing(window);
    let shown = window.shown_pattern().expect("a pattern");
    let page = shown.page(&window.session.document);
    let is_wanted = |at: CellPlace| {
        let section = page.open_box().filter(|_| at.is_in_box);
        let found = section.and_then(|section| page.rows().box_line_at(section, at.cursor.row));
        at.cursor.step == step
            && found.is_some_and(|line| matches!(line, BoxLine::Steps(name) if name == row))
    };
    let is_drawn_at =
        |cell: &UiGridCell| window.cell_under(&shown, None, *cell).is_some_and(&is_wanted);
    (target, drawn_cells(window).into_iter().find(is_drawn_at).expect("a cell drawn"))
}

/// A press of the main button on a row's cell on a step, once or a second time, let go where pressed.
fn click_step(window: &mut UiWindow, row: &str, step: usize, clicks: UiClickCount) {
    let (target, cell) = step_cell(window, row, step);
    window.perform(pressed_by(target, cell, UiPointerButton::Main, clicks));
    let (modifiers, phase) = (UiModifiers::default(), UiDragPhase::End);
    let (fraction, over, cell) = (0.0, Some(target), Some(cell));
    let let_go = UiDragStep { target, phase, fraction, over, modifiers, cell };
    window.perform(UiUserInput::Drag(let_go));
}

/// The window on a melodic pattern's Roll, the box Velocity open under the notes, and the first step that plays a note.
fn on_velocity_box() -> (UiWindow, String, usize) {
    let (window, name) = in_box(RowSection::Velocity);
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    let page = shown.page(document);
    let step = (0..page.step_count()).find(|step| page.rows().is_note(*step));
    (window, name, step.expect("the pattern plays a note"))
}

/// The value a step of a pattern has on a row.
fn value_on(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<Data> {
    let pattern = window.session.document.setlist().pattern(name)?;
    value(pattern, row, step).cloned()
}

/// Whether a dialog asking a text in its box is open.
fn is_box_open(window: &UiWindow) -> bool {
    matches!(window.subwindow(), UiSubwindowDescription::Open { text_box: Some(_), .. })
}

/// The window with its cursor put by the keys on a row's cell of a step, as the click put another window's.
fn by_keys_on(window: &UiWindow) -> UiWindow {
    let mut by_keys = on_velocity_box().0;
    by_keys.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    by_keys
}

/// One click on a toggle away from the cursor flips it as Space does there, as one undo step, and moves the cursor
/// onto it (3374 A).
#[test]
fn a_click_on_a_toggle_away_from_the_cursor_flips_it_and_moves_the_cursor_there() {
    let (mut window, name, step) = on_velocity_box();
    let accent = PatternRowWords::ACCENT;
    assert!(value_on(&window, &name, accent, step).is_none_or(|on| !on.is_true()), "off to begin");
    let steps = window.session.document.undo_step_count();
    click_step(&mut window, accent, step, UiClickCount::Single);
    assert_eq!(cursor_row(&window), (Some(accent), step), "the cursor moves there");
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let mut by_keys = by_keys_on(&window);
    press(&mut by_keys, &[SPACE_KEY]);
    assert_eq!(set(&window), set(&by_keys), "the click flips the toggle as Space does");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
}

/// One click on a row of choices away from the cursor opens its choices in the dropdown under the cell, changing
/// nothing, and moves the cursor onto it (3373 B); the choice clicked is written to the step.
#[test]
fn a_click_on_a_row_of_choices_opens_its_picker_under_the_cell() {
    let mut window = on_draws_box();
    let before = set(&window);
    click_step(&mut window, DRAW_ROW, UNUSED_STEP, UiClickCount::Single);
    assert_eq!(set(&window), before, "nothing changes until a choice is made");
    assert_eq!(cursor_row(&window), (Some(DRAW_ROW), UNUSED_STEP), "the cursor moves there");
    choose_shown(&mut window, MSG_REGISTER_SUBTRACTS);
    let subtracts = Some(Data::whole(DrawUse::SUBTRACT));
    assert_eq!(value_on(&window, TUNE, DRAW_ROW, UNUSED_STEP), subtracts);
    assert!(window.session.prompt().is_none(), "the picker closes once chosen");
}

/// The first draw's row of notes, and the steps of the set's tune, counted from 0, where the draw adds and where it is
/// not used.
const DRAW_ROW: &str = DRAW_NOTE_ROWS[0].1;
const ADDS_STEP: usize = 0;
const UNUSED_STEP: usize = 2;

/// The window on a tune whose first draw adds, subtracts and is not used, its Roll shown with the box Draws open.
fn on_draws_box() -> UiWindow {
    let document = Document::new(read_set("pages/draw_uses.yml"), None);
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(PageAddress::pattern(TUNE)), "the tune's page opens");
    down_into_drawing(&mut window, tabs::ROLL);
    let visit = window.session.navigation.trail_mut().top_mut();
    visit.cursor = Some(Focus::BoxButton(RowSection::Draws));
    press(&mut window, &[SPACE_KEY]);
    window
}

/// A choice of the dropdown open under a cell chosen by its words.
fn choose_shown(window: &mut UiWindow, words: &str) {
    let rows = cell_dropdown(window).expect("the picker is under the cell");
    let place = rows.iter().position(|row| row.iter().any(|cell| cell == words));
    let place = place.unwrap_or_else(|| panic!("{words} in {rows:?}"));
    let (choices, _) = window.session.picker().expect("the picker is open");
    let chosen = choices.keys[place].clone();
    window.answer_prompt(Reply::Choice(chosen));
}

#[test]
fn a_double_click_on_a_velocity_asks_its_number_in_a_box() {
    let (mut window, name, step) = on_velocity_box();
    let velocity = PatternRowWords::VELOCITY;
    click_step(&mut window, velocity, step, UiClickCount::Single);
    click_step(&mut window, velocity, step, UiClickCount::Double);
    assert!(is_box_open(&window), "two clicks ask the velocity in a box");
    let answered = 64;
    type_and_answer(&mut window, &answered.to_string());
    assert_eq!(value_on(&window, &name, velocity, step), Some(Data::whole(answered)));
}

/// Two clicks on a row of choices leave its picker open under the cell, the second click let be.
#[test]
fn a_double_click_on_a_row_of_choices_leaves_its_picker_open_under_the_cell() {
    let mut window = on_draws_box();
    let before = set(&window);
    click_step(&mut window, DRAW_ROW, ADDS_STEP, UiClickCount::Single);
    click_step(&mut window, DRAW_ROW, ADDS_STEP, UiClickCount::Double);
    assert_eq!(set(&window), before, "nothing changes until a choice is made");
    assert!(cell_dropdown(&window).is_some(), "the picker is open under the cell");
}

/// OK in the picker of a row that the step does not use, on the choice it opened on, leaves the set as it was, so that
/// the next undo takes back the edit made before.
#[test]
fn ok_with_nothing_changed_in_a_rows_picker_leaves_the_last_edit_to_undo() {
    let mut window = on_draws_box();
    let before = set(&window);
    click_step(&mut window, DRAW_ROW, ADDS_STEP, UiClickCount::Single);
    choose_shown(&mut window, MSG_REGISTER_SUBTRACTS);
    let edited = set(&window);
    assert_ne!(edited, before, "the draw subtracts");
    click_step(&mut window, DRAW_ROW, UNUSED_STEP, UiClickCount::Single);
    assert!(window.session.picker().is_some(), "the picker opens");
    press(&mut window, &[Key::Down, Key::Up, Key::Enter]);
    assert!(window.session.prompt().is_none(), "the picker is answered");
    assert_eq!(set(&window), edited);
    window.session.step_history(HistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo takes back the choice made before");
}

#[test]
fn a_secondary_click_on_a_cell_clears_it_as_bksp_does() {
    let (mut window, name, step) = on_velocity_box();
    let velocity = PatternRowWords::VELOCITY;
    click_step(&mut window, velocity, step, UiClickCount::Single);
    press(&mut window, &[LONGER_KEY]);
    assert!(value_on(&window, &name, velocity, step).is_some(), "a velocity to clear");
    let mut by_key = by_keys_on(&window);
    press(&mut by_key, &[LONGER_KEY, Key::Backspace]);
    let (target, cell) = step_cell(&mut window, velocity, step);
    window.perform(pressed_by(target, cell, UiPointerButton::Secondary, UiClickCount::Single));
    assert_eq!(value_on(&window, &name, velocity, step), None, "the secondary click clears it");
    assert_eq!(set(&window), set(&by_key), "as Bksp does");
}

/// One click on a kit's Accent lane, the cursor on the drum above it, flips the hit's accent and moves the cursor onto
/// the lane (3374 A); a second click of two flips nothing more.
#[test]
fn a_click_on_a_kits_accent_lane_away_from_the_cursor_flips_the_accent() {
    let accent = KitLane::Accent.label();
    let mut reader = kit();
    reader.press(SPACE_KEY);
    let step = cursor_cell(&reader).1;
    let mut by_key = kit();
    by_key.press(SPACE_KEY);
    to_lane(&mut by_key, KitLane::Accent);
    by_key.press(SPACE_KEY);
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        reader.click_step(accent, step, clicks);
        assert_eq!(reader.saved_set(), by_key.saved_set(), "the accent flips once: {clicks:?}");
    }
    assert_eq!(cursor_cell(&reader), (accent.to_string(), step), "the cursor moves");
}

/// A click on the Velocity lane of a step with no hit puts a hit at the Default velocity there, as Space does.
#[test]
fn a_click_on_a_kits_empty_velocity_lane_puts_a_hit_at_the_default_velocity() {
    let (mut reader, mut by_key) = (kit(), kit());
    let step = cursor_cell(&reader).1;
    by_key.press(SPACE_KEY);
    reader.click_step(KitLane::Velocity.label(), step, UiClickCount::Single);
    assert_eq!(reader.saved_set(), by_key.saved_set());
}

#[test]
fn a_secondary_click_on_a_kits_hit_erases_it_as_bksp_does() {
    let mut reader = kit();
    let (row, step) = cursor_cell(&reader);
    reader.press(SPACE_KEY);
    assert_eq!(notes(&reader), [note(&row, step, step)], "a hit to erase");
    reader.click_step_with_secondary(&row, step);
    assert_eq!(notes(&reader), [], "the secondary click erases the hit");
}
