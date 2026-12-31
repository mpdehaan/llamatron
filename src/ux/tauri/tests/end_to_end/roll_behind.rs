// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is behind the notes of a pattern's Roll and over them, used on the real page as a person uses it: the chords of
//! the scene, the lines between octaves over them, another pattern compared, the whole pattern drawn small, by which the
//! steps scroll, and the map of the rows beside the Roll whatever its number of steps.

use llamatron_math::Rational;
use serde_json::Value;

use crate::arrange::UiDragShown;
use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, ESCAPE, LEAST_SIZE, RIGHT, SINGLE_CLICK, TUNE_TRACK, UNDO,
};
use crate::edits::value_of;
use crate::lists::{choose_mode, close_list, PATTERNS};
use crate::main_paths::DELETE;
use crate::pattern_in_use::{shown, UiPatternOnPage, CHORDS_FIELD};
use crate::roll::drag;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// How far past the drawing's last word a drag goes on, which is past the overview's end.
const COLUMNS_PAST_THE_END: u32 = 20;
const STEPS_FIELD: &str = "Steps";
const COMPARE_FIELD: &str = "Compare with";
const MOST_LINES_OF_FIELDS: usize = 3;
/// The pattern compared, and the rows of the list under (none) it is on.
const COMPARED: &str = "lift tune";
const ROWS_DOWN: usize = 8;
const NONE: &str = "(none)";
/// The steps of the pattern as it opens, wider than the page, and a number of them narrower than it.
const MANY_STEPS: i64 = 128;
const FEW_STEPS: i64 = 8;
/// The step after the one the pattern opens on.
const SECOND_STEP: i64 = 2;
/// The key that goes to the first step, and the steps from there to the first that a chord sounds on.
const HOME: &str = "Home";
const STEPS_TO_A_CHORD: usize = 2;
/// The lowest note of an octave of the tests' set's scale, and how many octaves' lines the pictures' size shows.
const ROOT: &str = "G";
const OCTAVES_LINED: usize = 2;
/// The wheel turned by one row, a little more so that a row's exact height does not decide it, and the most rows gone
/// down to a chord's, or turned to bring the octaves' lines on screen.
const ONE_ROW: f64 = 1.5;
const MOST_ROWS: usize = 10;

/// A track's first clip opened from Arrange, on its pattern's Roll.
fn open_pattern_of(tour: &mut UiTour, track: &str) {
    let arrange = crate::test_arrange();
    let at = arrange.tracks().position(|header| header.name == track);
    let mut cells = arrange.scenes.iter().filter_map(|scene| scene.cells.get(at?));
    let Some(clip) = cells.find(|cell| cell.clip.is_some()) else {
        return tour.fault(format!("{track} has no clip"));
    };
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip.target, SINGLE_CLICK);
    tour.press(&[ENTER]);
}

/// The Roll of a tune used with what is behind its notes at the pictures' size of the window and at its least.
pub(crate) fn a_roll_shows_what_is_behind_its_notes_at_both_sizes(tour: &mut UiTour) {
    a_roll_shows_what_is_behind_its_notes(tour, "");
    tour.at_least_size(|tour| a_roll_shows_what_is_behind_its_notes(tour, LEAST_SIZE));
}

fn a_roll_shows_what_is_behind_its_notes(tour: &mut UiTour, size: &str) {
    open_pattern_of(tour, TUNE_TRACK);
    // The first track in the list of those that play chords, under (none), whose row stays chosen at the second size.
    tour.click(CHORDS_FIELD);
    tour.press(&[HOME, DOWN, ENTER]);
    go_down_to_the_roll(tour);
    tour.stop_in_any_size();
    tour.name_look(&format!("roll over its chords{size}"));
    the_rows_of_a_chord_have_one_shade(tour, size);
    the_overview_scrolls_the_steps(tour, size);
    the_map_is_beside_a_roll_of_any_steps(tour, size);
    a_pattern_dragged_over_compare_with_outlines_it(tour, size);
    a_pattern_chosen_is_compared(tour, size);
}

/// Down from a field over the Roll to its notes, past the lines of fields under it, of which a wide window has fewer.
fn go_down_to_the_roll(tour: &mut UiTour) {
    for _ in 0..MOST_LINES_OF_FIELDS {
        tour.press(&[DOWN]);
        if shown(tour).is_cursor_in_view {
            return;
        }
    }
    tour.fault("Down from the fields does not reach the Roll".to_string());
}

/// Each cell of a chord's rows is painted in one shade, the same with the cursor on one of them and on none; and every
/// octave on screen has its line, over the shades.
fn the_rows_of_a_chord_have_one_shade(tour: &mut UiTour, size: &str) {
    let off = shown(tour);
    let on = go_to_a_chord(tour, size);
    let is_off = !off.is_cursor_on_chord;
    tour.expect(is_off, "the Roll opens with its cursor on a chord's cell");
    let is_one = on.chord_shades.len() == 1 && on.chord_shades == off.chord_shades;
    let (with, without) = (&on.chord_shades, &off.chord_shades);
    tour.expect(is_one, format!("the shades with the cursor are {with:?}, without {without:?}"));
    tour.name_look(&format!("roll with its cursor on a chord{size}"));
    tour.press(&[HOME]);
}

/// The cursor moved down to a cell of the next chord's row under it, one that has no note, and the rows scrolled by the
/// wheel until two octaves' lines are on screen, one at the least size.
fn go_to_a_chord(tour: &mut UiTour, size: &str) -> UiPatternOnPage {
    tour.press(&[HOME]);
    tour.press(&[RIGHT; STEPS_TO_A_CHORD]);
    tour.press(&[DOWN]);
    let lines = if size == LEAST_SIZE { 1 } else { OCTAVES_LINED };
    let mut roll = shown(tour);
    for _ in 0..MOST_ROWS {
        if roll.is_cursor_on_chord {
            break;
        }
        tour.press(&[DOWN]);
        roll = shown(tour);
    }
    for _ in 0..MOST_ROWS {
        if roll.octave_rows.len() >= lines {
            break;
        }
        roll = tour.ask(&UiDoorStep::TurnWheel { lines: ONE_ROW, turns: 1 });
    }
    let is_there = roll.is_cursor_on_chord && roll.is_cursor_in_view;
    tour.expect(is_there, "the cursor is on no cell of a chord's row in view");
    expect_octave_lines(tour, &roll);
    roll
}

/// Every row of the scale's lowest note but the last on screen has an octave's line under it, and no other row.
fn expect_octave_lines(tour: &mut UiTour, roll: &UiPatternOnPage) {
    let mut rows = roll.notes();
    rows.pop();
    rows.retain(|note| note.trim_end_matches(|letter: char| letter.is_ascii_digit()) == ROOT);
    let is_lined = roll.octave_rows == rows && !rows.is_empty();
    tour.expect(
        is_lined,
        format!("the octaves' lines are under {:?}, not {rows:?}", roll.octave_rows),
    );
}

/// A press at the right end of the whole pattern small shows the pattern's last steps, and the frame dragged to its left
/// end the first; from the last ones a cursor key brings the cursor's step back.
fn the_overview_scrolls_the_steps(tour: &mut UiTour, size: &str) {
    let opened = shown(tour);
    let Some(end) = opened.overview_end() else {
        tour.expect(size == LEAST_SIZE, format!("no overview over the Roll: {opened:?}"));
        return;
    };
    let numbers = opened.step_numbers();
    drag(tour, end, (end.0, end.1 + COLUMNS_PAST_THE_END));
    let at_end = shown(tour).step_numbers();
    let is_at_end = at_end.last().is_some_and(|last| *last == MANY_STEPS.to_string());
    tour.expect(is_at_end, format!("a drag past the overview's end shows steps {at_end:?}"));
    tour.name_look(&format!("roll at the overview's end{size}"));
    drag(tour, end, (end.0, 0));
    let at_start = shown(tour).step_numbers();
    tour.expect(at_start == numbers, format!("the frame dragged back shows steps {at_start:?}"));
    drag(tour, end, end);
    tour.press(&[RIGHT]);
    let moved = shown(tour).step_numbers();
    let is_back = moved.iter().any(|step| *step == SECOND_STEP.to_string());
    tour.expect(is_back, format!("a cursor key after a press shows steps {moved:?}"));
}

/// The map of the rows is right beside the Roll's own right side, whether the Roll is as wide as the page or narrower.
fn the_map_is_beside_a_roll_of_any_steps(tour: &mut UiTour, size: &str) {
    the_map_is_beside_a_roll_of(tour, MANY_STEPS);
    tour.click(STEPS_FIELD);
    tour.press(&[ENTER]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: FEW_STEPS.to_string() });
    // The first ENTER answers the number of steps, the second that the notes past them are removed.
    tour.press(&[ENTER, ENTER]);
    the_map_is_beside_a_roll_of(tour, FEW_STEPS);
    tour.stop_in_any_size();
    tour.name_look(&format!("roll of {FEW_STEPS} steps{size}"));
    tour.press(&[UNDO]);
}

/// The Roll shows a number of steps, by its field and by the numbers over its steps, as many as fit in its room, and the
/// map of the rows is right beside it.
fn the_map_is_beside_a_roll_of(tour: &mut UiTour, count: i64) {
    let steps = value_of(tour, STEPS_FIELD).value;
    tour.expect(steps == Some(count.to_string()), format!("Steps shows {steps:?}, not {count}"));
    let roll = shown(tour);
    let numbers = roll.step_numbers();
    let last = Rational::parse_whole::<i64>(numbers.last().map_or("", String::as_str));
    let is_shown = last.is_ok_and(|last| last <= count);
    tour.expect(is_shown, format!("{count} steps end at {numbers:?}"));
    let is_beside = roll.is_map_beside_rows();
    tour.expect(is_beside, format!("no map beside a Roll of {count} steps: {roll:?}"));
}

/// A pattern of the sidebar dragged over Compare with outlines the field, and let go there it is compared until Bksp
/// takes it away.
fn a_pattern_dragged_over_compare_with_outlines_it(tour: &mut UiTour, size: &str) {
    choose_mode(tour, PATTERNS);
    tour.click(COMPARE_FIELD);
    tour.press(&[ESCAPE]);
    let (from, onto) = (COMPARED.to_string(), COMPARE_FIELD.to_string());
    let dragged: UiDragShown = tour.ask(&UiDoorStep::DragRowOver { from, onto });
    let is_drawn = dragged.is_outline_drawn(COMPARED);
    tour.expect(is_drawn, format!("{COMPARED} over {COMPARE_FIELD} is drawn {dragged:?}"));
    tour.name_look(&format!("roll with a pattern dragged over {COMPARE_FIELD}{size}"));
    let _: Value = tour.ask(&UiDoorStep::LetGo);
    expect_compared(tour, COMPARED);
    tour.press(&[DELETE]);
    expect_compared(tour, NONE);
    close_list(tour);
}

/// Compare with shows a pattern's name, or that none is chosen.
fn expect_compared(tour: &mut UiTour, expected: &str) {
    let compared = value_of(tour, COMPARE_FIELD).value;
    let is_shown = compared.as_deref() == Some(expected);
    tour.expect(is_shown, format!("Compare with shows {compared:?}, not {expected}"));
}

/// A pattern chosen in the list Compare with opens is drawn behind the notes until Bksp takes it away.
fn a_pattern_chosen_is_compared(tour: &mut UiTour, size: &str) {
    tour.click(COMPARE_FIELD);
    tour.press(&[DOWN; ROWS_DOWN]);
    tour.name_look(&format!("list of patterns to compare{size}"));
    tour.press(&[ENTER]);
    expect_compared(tour, COMPARED);
    go_down_to_the_roll(tour);
    go_to_a_chord(tour, size);
    tour.stop_in_any_size();
    tour.name_look(&format!("roll with a pattern compared{size}"));
    tour.click(COMPARE_FIELD);
    tour.press(&[ESCAPE]);
    tour.press(&[DELETE]);
    expect_compared(tour, NONE);
}
