// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll and a kit's grid by the mouse, as the page sends a person's clicks and drags on their characters: a
//! click on an empty cell of the roll puts a note there as Space does and plays it, a click on a note only moves the
//! cursor, a note dragged by its body moves and by its right edge stretches, as one undo step, leaving a note it passes
//! over as it was; two clicks on a note open its Chord dialog; a click on a kit's voice puts a hit there as Space does.

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::pattern::notes::note_span;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_playback::realtime::preview::PreviewSource;
use llamatron_session::input::key::Key;

use super::*;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::history::UiHistoryDirection;
use crate::window::input::{UiDragPhase, UiModifiers, UiPointerButton, UiUserInput};
use crate::window::kit_keys_tests::on_kit;
use crate::window::pattern_edits_tests::{press, set};
use crate::window::roll_keys_tests::on_roll;

const SPACE_KEY: Key = Key::Space;
/// How many steps the tests drag a note along or stretch it by.
const STEPS_DRAGGED: usize = 2;

/// The window on a melodic pattern's Roll, its notes taken away so that the tests' notes have room.
fn on_empty_roll() -> UiWindow {
    let mut window = on_roll();
    let name = roll_name(&window);
    let cleared = window.session.document.change_pattern(&name, |pattern| {
        let steps = 0..pattern.step_count() as usize;
        let cleared = steps.into_iter().try_for_each(|step| pattern.clear_sound(step));
        cleared.map_err(Refused::from)
    });
    assert!(cleared.is_ok(), "the pattern's notes are taken away");
    window
}

/// The target of the page's drawing.
fn drawing(window: &mut UiWindow) -> UiTargetId {
    let _ = window.description();
    let grid = window.live_page().and_then(|page| page.grid);
    grid.and_then(|grid| grid.target).expect("the page's drawing")
}

/// A press of the main button on a character of a target.
fn pressed(target: UiTargetId, cell: UiGridCell, clicks: UiClickCount) -> UiUserInput {
    let button = UiPointerButton::Main;
    UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: Some(cell) })
}

/// A step of a drag begun on a target, the pointer over a character of it.
fn dragged(target: UiTargetId, phase: UiDragPhase, cell: UiGridCell) -> UiUserInput {
    let modifiers = UiModifiers::default();
    let (fraction, over, cell) = (0.0, Some(target), Some(cell));
    UiUserInput::Drag(UiDragStep { target, phase, fraction, over, modifiers, cell })
}

/// A click on a character of the page's drawing, let go where it was pressed.
fn click(window: &mut UiWindow, cell: UiGridCell) {
    let target = drawing(window);
    window.perform(pressed(target, cell, UiClickCount::Single));
    window.perform(dragged(target, UiDragPhase::End, cell));
}

/// A press on a character of the page's drawing, moved over others in turn and let go on the last.
fn drag(window: &mut UiWindow, from: UiGridCell, through: &[UiGridCell]) {
    let target = drawing(window);
    window.perform(pressed(target, from, UiClickCount::Single));
    for (place, cell) in through.iter().enumerate() {
        let phase = if place == 0 { UiDragPhase::Start } else { UiDragPhase::Move };
        window.perform(dragged(target, phase, *cell));
    }
    let last = through.last().copied().unwrap_or(from);
    window.perform(dragged(target, UiDragPhase::End, last));
}

/// The first character of the roll's drawing whose cell is wanted.
fn cell_where(window: &mut UiWindow, wanted: impl Fn(RollSpot) -> bool) -> UiGridCell {
    let _ = drawing(window);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    let found = drawn_cells(window)
        .into_iter()
        .find(|cell| window.roll_spot(&shown, *cell).is_some_and(&wanted));
    found.expect("a cell drawn")
}

/// Every character of the page's drawing, line by line.
fn drawn_cells(window: &UiWindow) -> Vec<UiGridCell> {
    let grid = window.live_page().and_then(|page| page.grid).expect("the page's drawing");
    (0..)
        .zip(&grid.lines)
        .flat_map(|(line, text)| {
            (0..text.chars().count() as u32).map(move |column| UiGridCell { line, column })
        })
        .collect()
}

/// The roll of the pattern the window shows.
fn roll_name(window: &UiWindow) -> String {
    shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern")
        .name
}

/// The cell of a step at a pitch, on its body or its right edge.
fn spot_cell(window: &mut UiWindow, pitch: i64, step: usize, grip: RollGrip) -> UiGridCell {
    cell_where(window, |spot| spot == RollSpot { pitch, step, grip })
}

/// The first empty step drawn with a step free after it for the tests' drags, and the pitch of the roll's cursor row.
fn empty_spot(window: &mut UiWindow) -> RollSpot {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    let is_free = |step: usize| {
        (step..=step + 2 * STEPS_DRAGGED).all(|each| !roll.covering.contains_key(&each))
    };
    let steps = roll.pattern.step_count() as usize;
    let step = (0..steps.saturating_sub(2 * STEPS_DRAGGED)).find(|step| is_free(*step));
    let step = step.unwrap_or_else(|| panic!("no room in {:?} of {steps}", roll.covering));
    drop(roll);
    let cell = cell_where(window, |spot| spot.step == step && spot.grip == RollGrip::Body);
    let shown = shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern");
    window.roll_spot(&shown, cell).expect("the empty cell")
}

/// The pitch the note starting on a step sounds, where one starts there.
fn pitch_at(window: &UiWindow, step: usize) -> Option<i64> {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    roll.pattern.has_sound(step).then(|| roll.pitch_of(step)).flatten()
}

#[test]
fn a_click_on_an_empty_cell_puts_a_note_as_space_does_and_plays_it() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let mut by_key = on_empty_roll();
    by_key.session.navigation.trail_mut().top_mut().pattern.go_to_step(spot.step);
    by_key.session.navigation.trail_mut().top_mut().pattern.go_to_pitch(Some(spot.pitch));
    press(&mut by_key, &[SPACE_KEY]);
    let steps = window.session.document.undo_step_count();
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    assert_eq!(set(&window), set(&by_key), "the click puts the note Space puts");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    assert_eq!(
        window.session.navigation.trail().top().pattern.step(),
        spot.step,
        "the cursor on the cell clicked"
    );
    let heard = window.session.playback.preview().playing();
    assert_eq!(heard, Some(&PreviewSource::Note(roll_name(&window))), "the note is heard");
    let before = set(&window);
    click(&mut window, cell);
    assert_eq!(set(&window), before, "a click on a note leaves it");
    assert_eq!(pitch_at(&window, spot.step), Some(spot.pitch));
}

#[test]
fn a_note_dragged_by_its_body_moves_and_one_undo_takes_it_back() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    let before = set(&window);
    let other = cell_where(&mut window, |each| {
        each.step == spot.step + STEPS_DRAGGED
            && each.pitch != spot.pitch
            && each.grip == RollGrip::Body
    });
    let to = window.roll_spot(
        &shown_pattern(&window.session.document, window.session.navigation.trail().top())
            .expect("a pattern"),
        other,
    );
    let to = to.expect("a cell to drag to");
    drag(&mut window, cell, &[other]);
    assert_eq!(pitch_at(&window, spot.step), None, "the step left is empty");
    assert_eq!(pitch_at(&window, to.step), Some(to.pitch), "the note starts where it was dropped");
    window.step_history(UiHistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo step takes the whole drag back");
}

#[test]
fn a_note_passed_over_in_a_drag_is_left_as_it_was() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, first);
    let passed_step = spot.step + span_at(&window, spot.step);
    let passed = spot_cell(&mut window, spot.pitch, passed_step, RollGrip::Body);
    click(&mut window, passed);
    let beyond_step = passed_step + span_at(&window, passed_step);
    assert_eq!(pitch_at(&window, passed_step), Some(spot.pitch), "the note to pass over");
    let first = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    let beyond = spot_cell(&mut window, spot.pitch, beyond_step, RollGrip::Body);
    drag(&mut window, first, &[passed, beyond]);
    assert_eq!(pitch_at(&window, passed_step), Some(spot.pitch), "the note passed over");
    assert_eq!(pitch_at(&window, beyond_step), Some(spot.pitch), "the note dragged");
}

/// How many steps the note starting on a step lasts.
fn span_at(window: &UiWindow, step: usize) -> usize {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    note_span(roll.pattern, step, roll.step_size)
}

#[test]
fn a_note_dragged_by_its_right_edge_ends_on_the_step_let_go() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let start = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, start);
    let span = |window: &UiWindow| span_at(window, spot.step);
    let last = spot.step + span(&window) - 1;
    let edge = spot_cell(&mut window, spot.pitch, last, RollGrip::RightEdge);
    let longer = spot_cell(&mut window, spot.pitch, spot.step + STEPS_DRAGGED, RollGrip::RightEdge);
    drag(&mut window, edge, &[longer]);
    assert_eq!(span(&window), STEPS_DRAGGED + 1, "stretched to the step let go on");
    let shorter = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::RightEdge);
    drag(&mut window, longer, &[shorter]);
    assert_eq!(span(&window), 1, "shortened to its own step");
}

#[test]
fn a_click_on_a_kits_voice_puts_a_hit_as_space_does() {
    let mut window = on_kit();
    let mut by_key = on_kit();
    let target = drawing(&mut window);
    let before = set(&window);
    let clicked = drawn_cells(&window).into_iter().find(|cell| {
        window.perform(pressed(target, *cell, UiClickCount::Single));
        window.perform(dragged(target, UiDragPhase::End, *cell));
        set(&window) != before
    });
    assert!(clicked.is_some(), "a click on the kit's grid puts a hit");
    by_key.session.navigation.trail_mut().top_mut().pattern =
        window.session.navigation.trail().top().pattern.clone();
    let clicked = set(&window);
    window.step_history(UiHistoryDirection::Undo);
    assert_eq!(set(&window), before, "one undo step");
    press(&mut by_key, &[SPACE_KEY]);
    assert_eq!(set(&by_key), clicked, "the click puts the hit Space puts");
}

#[test]
fn two_clicks_on_a_note_open_its_chord_dialog() {
    let mut window = on_empty_roll();
    let spot = empty_spot(&mut window);
    let cell = spot_cell(&mut window, spot.pitch, spot.step, RollGrip::Body);
    click(&mut window, cell);
    let target = drawing(&mut window);
    window.perform(pressed(target, cell, UiClickCount::Double));
    assert!(
        matches!(window.step_dialog, Some(UiStepDialog::Chord(_))),
        "two clicks on a note open its Chord dialog"
    );
}
