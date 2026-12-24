// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is behind the notes of a pattern's Roll and over them, used on the real page as a person uses it: the chords of
//! the scene, another pattern compared, the whole pattern drawn small, by which the steps scroll, and the bar of the rows beside the Roll whatever
//! its number of steps.

use serde_json::Value;

use crate::constants::{ARRANGE_KEY, DOWN, ENTER, JUMP, SINGLE_CLICK, TUNE_TRACK, UNDO};
use crate::edits::value_of;
use crate::main_paths::DELETE;
use crate::pattern_in_use::{shown, RIGHT, ROLL_TAB};
use crate::roll::drag;
use crate::tour::UiTour;
use crate::wizard_steps::LEAST_SIZE;
use crate::UiDoorStep;

const STEPS_FIELD: &str = "Steps";
const COMPARE_FIELD: &str = "Compare with";
/// The pattern compared, and the rows of the list under (none) it is on.
const COMPARED: &str = "lift tune";
const ROWS_DOWN: usize = 6;
const NONE: &str = "(none)";
/// The steps of the pattern as it opens, wider than the page, and a number of them narrower than it.
const MANY_STEPS: &str = "128";
const FEW_STEPS: &str = "8";
/// The step after the one the pattern opens on.
const SECOND_STEP: &str = "2";

/// The pattern of a track's first clip opened from Arrange, on its Roll.
fn open_pattern_of(tour: &mut UiTour, track: &str) {
    let arrange = crate::test_arrange();
    let at = arrange.tracks().position(|header| header.name == track);
    let mut cells = arrange.scenes.iter().filter_map(|scene| scene.cells.get(at?));
    let Some(clip) = cells.find(|cell| cell.clip.is_some()) else {
        return tour.fault(format!("{track} has no clip"));
    };
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip.target, SINGLE_CLICK);
    tour.press(&[ENTER, JUMP]);
    tour.click(ROLL_TAB);
}

/// The Roll of a tune used with what is behind its notes at the pictures' size of the window and at its least.
pub(crate) fn a_roll_shows_what_is_behind_its_notes_at_both_sizes(tour: &mut UiTour) {
    a_roll_shows_what_is_behind_its_notes(tour, "");
    tour.at_least_size(|tour| a_roll_shows_what_is_behind_its_notes(tour, LEAST_SIZE));
}

fn a_roll_shows_what_is_behind_its_notes(tour: &mut UiTour, size: &str) {
    open_pattern_of(tour, TUNE_TRACK);
    tour.stop_in_any_size();
    tour.picture_named(&format!("roll over its chords{size}"));
    the_overview_scrolls_the_steps(tour, size);
    the_bar_is_beside_a_roll_of_any_steps(tour, size);
    a_pattern_chosen_is_compared(tour, size);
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
    drag(tour, end, end);
    let at_end = shown(tour).step_numbers();
    let is_at_end = at_end.last().is_some_and(|last| last == MANY_STEPS);
    tour.expect(is_at_end, format!("a press on the overview's end shows steps {at_end:?}"));
    tour.picture_named(&format!("roll at the overview's end{size}"));
    drag(tour, end, (end.0, 0));
    let at_start = shown(tour).step_numbers();
    tour.expect(at_start == numbers, format!("the frame dragged back shows steps {at_start:?}"));
    drag(tour, end, end);
    tour.press(&[RIGHT]);
    let moved = shown(tour).step_numbers();
    let is_back = moved.iter().any(|step| step == SECOND_STEP);
    tour.expect(is_back, format!("a cursor key after a press shows steps {moved:?}"));
}

/// The bar of the rows is right beside the Roll's own right side, whether the Roll is as wide as the page or narrower.
fn the_bar_is_beside_a_roll_of_any_steps(tour: &mut UiTour, size: &str) {
    the_bar_is_beside_a_roll_of(tour, MANY_STEPS);
    tour.click(STEPS_FIELD);
    tour.press(&[ENTER]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: FEW_STEPS.to_string() });
    // The first ENTER answers the number of steps, the second that the notes past them are removed.
    tour.press(&[ENTER, ENTER]);
    the_bar_is_beside_a_roll_of(tour, FEW_STEPS);
    tour.stop_in_any_size();
    tour.picture_named(&format!("roll of {FEW_STEPS} steps{size}"));
    tour.press(&[UNDO]);
}

/// The Roll shows a number of steps, by its field and by the numbers over its steps, as many as fit in its room, and the
/// bar is right beside it.
fn the_bar_is_beside_a_roll_of(tour: &mut UiTour, count: &str) {
    let steps = value_of(tour, STEPS_FIELD).value;
    tour.expect(steps.as_deref() == Some(count), format!("Steps shows {steps:?}, not {count}"));
    let roll = shown(tour);
    let numbers = roll.step_numbers();
    let [last, most] = [numbers.last().map_or("", String::as_str), count].map(str::parse::<usize>);
    let is_shown = last.is_ok_and(|last| most.is_ok_and(|most| last <= most));
    tour.expect(is_shown, format!("{count} steps end at {numbers:?}"));
    let is_beside = roll.bar.as_ref().is_some_and(|bar| bar.is_beside_rows);
    tour.expect(is_beside, format!("no bar beside a Roll of {count} steps: {:?}", roll.bar));
}

/// A pattern chosen in the list Compare with opens is drawn behind the notes until Bksp takes it away.
fn a_pattern_chosen_is_compared(tour: &mut UiTour, size: &str) {
    tour.click(COMPARE_FIELD);
    tour.press(&[DOWN; ROWS_DOWN]);
    tour.picture_named(&format!("list of patterns to compare{size}"));
    tour.press(&[ENTER]);
    let compared = value_of(tour, COMPARE_FIELD).value;
    let is_chosen = compared.as_deref() == Some(COMPARED);
    tour.expect(is_chosen, format!("Compare with shows {compared:?}, not {COMPARED}"));
    tour.stop_in_any_size();
    tour.picture_named(&format!("roll with a pattern compared{size}"));
    tour.press(&[DELETE]);
    let left = value_of(tour, COMPARE_FIELD).value;
    tour.expect(left.as_deref() == Some(NONE), format!("Bksp leaves {left:?} compared"));
}
