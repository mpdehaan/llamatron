// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by the mouse, through the real page as a person's pointer reaches it, on a pattern's Roll: a click
//! on an empty cell draws a note there, the note dragged by its body two steps on leaves its cell empty and is drawn
//! there, and dragged by its right edge a step on is drawn a step longer; each is taken back by Undo.

use serde::Deserialize;

use crate::constants::UNDO;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The characters the roll draws a note's cells with, the cursor's note shaded.
const NOTE_MARKS: [char; 2] = ['\u{2588}', '\u{2593}'];
/// A cell's width in characters, and the divider's after it: the columns from one step's cell to the next.
const CELL_WIDTH: u32 = 5;
const STEP_COLUMNS: u32 = CELL_WIDTH + 1;
/// The steps the tour drags a note on.
const STEPS_DRAGGED: u32 = 2;
/// The characters that draw the roll's boxes, a cell's divider among them.
const BOX_DRAWING: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257f}';
/// The drawing's top left corner, where no cell is.
const CORNER: (u32, u32) = (0, 0);

/// The drawing's lines as the door read them after a press.
#[derive(Deserialize)]
struct UiDrawingLines {
    lines: Vec<String>,
}

/// A press on the drawing at a character, let go at another; the drawing's lines after.
pub(crate) fn drag(tour: &mut UiTour, from: (u32, u32), to: (u32, u32)) -> Vec<String> {
    let drawn: UiDrawingLines = tour.ask(&UiDoorStep::DragDrawing { from, to });
    drawn.lines
}

/// Whether a line draws a note at a column.
fn is_note_at(lines: &[String], (line, column): (u32, u32)) -> bool {
    let character = lines.get(line as usize).and_then(|text| text.chars().nth(column as usize));
    character.is_some_and(|character| NOTE_MARKS.contains(&character))
}

/// How many characters of a line draw notes.
fn note_columns(lines: &[String], line: u32) -> usize {
    let text = lines.get(line as usize).map_or("", String::as_str);
    text.chars().filter(|character| NOTE_MARKS.contains(character)).count()
}

/// The first column of an empty cell of a pitch row with room for the tour's drag after it: a run of a cell's width of
/// spaces between dividers, with nothing drawn on the row after it.
fn empty_cell(lines: &[String]) -> Option<(u32, u32)> {
    let blank = " ".repeat(CELL_WIDTH as usize);
    (0..).zip(lines).find_map(|(line, text)| {
        let characters: Vec<char> = text.chars().collect();
        let has_note = characters.iter().any(|character| NOTE_MARKS.contains(character));
        let at = (1..characters.len()).find(|at| {
            let cell: String = characters.iter().skip(*at).take(CELL_WIDTH as usize).collect();
            cell == blank && BOX_DRAWING.contains(&characters[at - 1])
        })?;
        let room = at + (STEPS_DRAGGED * 2 * STEP_COLUMNS) as usize <= characters.len();
        (!has_note && room).then(|| (line, u32::try_from(at).unwrap_or_default()))
    })
}

/// On a pattern's Roll: a note clicked onto an empty cell, dragged on by its body and stretched by its right edge, each
/// seen in the drawing, then all taken back.
pub(crate) fn the_roll_takes_a_note_dragged_and_stretched_by_the_mouse(tour: &mut UiTour) {
    let lines = drag(tour, CORNER, CORNER);
    let Some((line, column)) = empty_cell(&lines) else {
        tour.fault(format!("the Roll draws no empty cell to click: {lines:#?}"));
        return;
    };
    let clicked = drag(tour, (line, column), (line, column));
    let shown = clicked.get(line as usize).cloned().unwrap_or_default();
    let problem =
        format!("a click on the empty cell at {line}, {column} draws no note there: {shown:?}");
    tour.expect(is_note_at(&clicked, (line, column)), problem);
    let moved_to = column + STEPS_DRAGGED * STEP_COLUMNS;
    let moved = drag(tour, (line, column), (line, moved_to));
    tour.expect(
        !is_note_at(&moved, (line, column)),
        "the note dragged on still starts where it was",
    );
    tour.expect(
        is_note_at(&moved, (line, moved_to)),
        "the note dragged on is not drawn where let go",
    );
    let before = note_columns(&moved, line);
    let text = moved.get(line as usize).map_or("", String::as_str);
    let last =
        text.chars().collect::<Vec<char>>().iter().rposition(|each| NOTE_MARKS.contains(each));
    let end = last.and_then(|last| u32::try_from(last).ok()).unwrap_or(moved_to);
    let stretched = drag(tour, (line, end), (line, end + STEP_COLUMNS));
    let after = note_columns(&stretched, line);
    tour.expect(
        after > before,
        format!(
            "the note's right edge dragged a step on draws {after} columns, not more than {before}"
        ),
    );
    tour.press(&[UNDO, UNDO, UNDO]);
}
