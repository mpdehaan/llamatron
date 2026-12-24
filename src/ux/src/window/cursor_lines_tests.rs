// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The cursor of a pattern's drawings, by keys: on the Grid and the Kit its whole row and whole column are lit and follow
//! the arrows, down every section of the Grid; on the Roll the name of its row and the number of its step alone; and its
//! own cell alone is framed, inside a long note too.

use llamatron_drawing::drawn::{DotArea, Drawing, Role, RoleRun};
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::{MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB};

use super::*;
use crate::testing::{box_areas, UiDescriptionReader};
use crate::window::drum_roll_tests::{on_roll, VOICED_BEAT};
use crate::window::kit_keys_tests::on_kit;
use crate::window::note_names_tests::SHARP_KEY;
use crate::window::pattern_keys_tests::{on_grid, open_every_section};
use crate::window::roll_keys_tests::on_roll as on_melodic_roll;

const LONGER_KEY: Key = Key::Character(']');
/// How many steps the test's note is made longer by.
const STEPS_LONGER: usize = 3;

/// A page's cursor as drawn: its frame, the one row lit, and each drawing's parts of the column lit.
struct UiLitCursor {
    frame: DotArea,
    row: DotArea,
    columns: Vec<Vec<DotArea>>,
}

/// Whether an area covers another's dots across.
fn covers_across(area: &DotArea, inner: &DotArea) -> bool {
    area.left <= inner.left && inner.left + inner.width <= area.left + area.width
}

/// Whether the lit row and column of a drawing are drawn before any line, note or frame, which stand over them.
fn is_lit_under_everything(drawing: &Drawing) -> bool {
    let is_lit = |role: Role| role == Role::CursorLine;
    let mut later = drawing.primitives.iter().skip_while(|shape| is_lit(shape.role()));
    later.all(|shape| !is_lit(shape.role()))
}

/// The boxes of a role in each of the page's drawings.
fn areas_of(reader: &UiDescriptionReader, role: Role) -> Vec<Vec<DotArea>> {
    reader.drawings().iter().map(|drawing| box_areas(drawing, role)).collect()
}

/// The frame of the page's cursor, one among its drawings.
fn drawn_frame(reader: &UiDescriptionReader) -> DotArea {
    let frames = areas_of(reader, Role::Cursor).concat();
    assert_eq!(frames.len(), 1, "one frame");
    frames[0]
}

/// The page's cursor as its drawings show it, one frame and one row lit among them.
fn drawn_cursor(reader: &UiDescriptionReader) -> UiLitCursor {
    let drawings = reader.drawings();
    assert!(drawings.iter().all(|drawing| is_lit_under_everything(drawing)), "lit first");
    let frame = drawn_frame(reader);
    let is_row = |area: &DotArea| area.width > 2 * frame.width;
    let lit = areas_of(reader, Role::CursorLine);
    let (wide, columns): (Vec<Vec<DotArea>>, Vec<Vec<DotArea>>) =
        lit.into_iter().map(|each| each.into_iter().partition(is_row)).unzip();
    let rows = wide.concat();
    assert_eq!(rows.len(), 1, "one row lit");
    UiLitCursor { frame, row: rows[0], columns }
}

/// The cursor's row is lit whole at its frame's line, and its column in every drawing, at its frame's cell.
fn assert_lit(cursor: &UiLitCursor, place: &str) {
    let UiLitCursor { frame, row, columns } = cursor;
    assert_eq!((row.top, row.height), (frame.top, frame.height), "{place}: the frame's row");
    assert!(covers_across(row, frame), "{place}: the row passes the frame");
    let is_at_frame = |area: &DotArea| {
        area.left < frame.left + frame.width && frame.left < area.left + area.width
    };
    for lit in columns {
        assert!(!lit.is_empty(), "{place}: the column lit in every drawing");
        assert!(lit.iter().all(is_at_frame), "{place}: at the frame's cell");
    }
}

/// Right takes the lit column a cell on and leaves the row; Down takes the row to the next and leaves the column.
fn assert_follows_the_arrows(window: UiWindow, place: &str) -> usize {
    let mut reader = UiDescriptionReader::of(window);
    let at = drawn_cursor(&reader);
    assert_lit(&at, place);
    reader.press(Key::Right);
    let right = drawn_cursor(&reader);
    assert_lit(&right, place);
    assert!(right.frame.left > at.frame.left, "{place}: Right moves the column");
    assert_eq!(right.row, at.row, "{place}: and leaves the row");
    reader.press(Key::Down);
    let down = drawn_cursor(&reader);
    assert_lit(&down, place);
    assert_ne!(down.row.top, right.row.top, "{place}: Down moves the row");
    assert_eq!(down.frame.left, right.frame.left, "{place}: and leaves the column");
    down.columns.len()
}

/// The cursor's frame on a Roll, with the two places lit: the name of its row, left of the steps at the frame's row, and
/// the number of its step, over the rows at the frame's step. No row and no column is lit.
fn lit_labels(reader: &UiDescriptionReader) -> (DotArea, DotArea, DotArea) {
    assert_eq!(areas_of(reader, Role::CursorLine).concat(), [], "no row and no column is lit");
    let frame = drawn_frame(reader);
    let lit = areas_of(reader, Role::CursorLabel).concat();
    let [name, number] = lit[..] else { panic!("two places are lit: {lit:?}") };
    assert_eq!((name.top, name.height), (frame.top, frame.height), "the frame's row");
    assert!(name.left + name.width <= frame.left, "the row's name, left of its cells");
    assert_eq!((number.left, number.width), (frame.left, frame.width), "the frame's step");
    assert!(number.top + number.height <= name.top, "the step's number, over the rows");
    (frame, name, number)
}

/// On a melodic pattern's Roll and a drum's, Right goes to the next step's number and Up to the name of the row over.
#[test]
fn on_the_roll_the_cursor_lights_its_rows_name_and_its_steps_number_alone() {
    for window in [on_melodic_roll(), on_roll(VOICED_BEAT)] {
        let mut reader = UiDescriptionReader::of(window);
        let (frame, name, number) = lit_labels(&reader);
        reader.press(Key::Right);
        let (_, right_name, right_number) = lit_labels(&reader);
        assert_eq!(right_name, name, "Right leaves the row");
        assert_eq!(right_number.left, number.left + frame.width, "Right goes to the next step");
        reader.press(Key::Up);
        let (_, up_name, up_number) = lit_labels(&reader);
        assert!(up_name.top < right_name.top, "Up goes to the row over");
        assert_eq!(up_number, right_number, "Up leaves the step");
    }
}

/// The cells of each run of the Roll's text that has a role, and the roles of the names of the rows' notes among them.
fn runs_of_text(reader: &UiDescriptionReader) -> (Vec<(u32, u32, u32)>, Vec<Role>) {
    let runs = &reader.drawings()[0].runs;
    let is_name = |run: &&RoleRun| matches!(run.role, Role::Label | Role::Remark);
    let names = runs.iter().filter(is_name).map(|run| run.role).collect();
    (runs.iter().map(|run| (run.line, run.column, run.width)).collect(), names)
}

/// The name of a note outside the scale is dim but while the cursor is on its row. Each run of the text is over the same
/// cells in both, so that the page changes a name's shade and lays out no line again.
#[test]
fn on_the_roll_a_name_that_is_dim_once_the_cursor_leaves_changes_its_role_alone() {
    let mut reader = UiDescriptionReader::of(on_melodic_roll());
    reader.press(SHARP_KEY);
    let (cells, names) = runs_of_text(&reader);
    assert!(!names.contains(&Role::Remark), "the cursor is on the note outside: {names:?}");
    reader.press(Key::Down);
    let (left_cells, left_names) = runs_of_text(&reader);
    assert!(left_names.contains(&Role::Remark), "its name is dim: {left_names:?}");
    assert_eq!(left_cells, cells, "the same runs of text");
}

/// The glass is left clear inside the cursor's frame where its cell has a note, and an empty cell has its row's shade up
/// to the frame.
#[test]
fn on_the_roll_only_a_cell_with_a_note_is_clear_inside_the_cursors_frame() {
    let mut reader = UiDescriptionReader::of(on_melodic_roll());
    let has_note = |reader: &UiDescriptionReader| {
        let frame = drawn_frame(reader);
        areas_of(reader, Role::Note).concat().iter().any(|note| {
            note.left < frame.left + frame.width
                && frame.left < note.left + note.width
                && frame.top < note.top + note.height
                && note.top < frame.top + frame.height
        })
    };
    let is_clear =
        |reader: &UiDescriptionReader| !areas_of(reader, Role::CursorGap).concat().is_empty();
    assert!(has_note(&reader) && is_clear(&reader), "the Roll opens on a note");
    reader.press(Key::Up);
    assert!(!has_note(&reader) && !is_clear(&reader), "no note over it");
}

#[test]
fn the_cursors_row_and_column_are_lit_on_the_kit_and_follow_the_arrows() {
    assert_follows_the_arrows(on_kit(), MSG_WINDOW_KIT_TAB);
}

/// The Grid is a drawing above its sections and one in each open section: the cursor's column is lit down all of them.
#[test]
fn the_cursors_column_is_lit_down_every_section_of_the_grid() {
    let (mut window, _) = on_grid();
    open_every_section(&mut window);
    let drawings = assert_follows_the_arrows(window, MSG_WINDOW_GRID_TAB);
    assert!(drawings > 1, "the Grid has sections");
}

/// Inside a long note the cursor's frame is its own cell's alone, a dot of glass left clear inside it, and moves along
/// the note with the arrows.
#[test]
fn inside_a_long_note_the_cursor_frames_its_own_cell() {
    let mut reader = UiDescriptionReader::of(on_roll(VOICED_BEAT));
    reader.press(Key::Space);
    for _ in 0..STEPS_LONGER {
        reader.press(LONGER_KEY);
    }
    let at = drawn_frame(&reader);
    let notes = box_areas(reader.drawings()[0], Role::Note);
    let mut under = notes.iter().filter(|note| note.top > at.top && note.top < at.top + at.height);
    assert!(under.any(|note| note.width > 2 * at.width), "a note longer than the frame: {notes:?}");
    reader.press(Key::Right);
    let next = drawn_frame(&reader);
    assert_eq!((next.width, next.left), (at.width, at.left + at.width), "the note's next cell");
    let gap = box_areas(reader.drawings()[0], Role::CursorGap);
    assert!(!gap.is_empty() && gap.iter().all(|area| covers_across(&next, area)), "{gap:?}");
}
