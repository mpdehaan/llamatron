// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by the mouse, through the real page as a person's pointer reaches it, on a pattern's Roll: a click
//! on an empty cell draws a note there, the note dragged by its body two steps on leaves its cell empty and is drawn
//! there, and dragged by its right edge a step on is drawn a step longer; each is taken back by Undo. The Roll's
//! pictures on every glass color, silent and listened to.

use llamatron_ux::window::glass::UiGlassColor;
use serde::Deserialize;

use crate::constants::{LISTEN, NEXT_GLASS, UNDO};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// A cell's width in characters, and the divider's after it: the columns from one step's cell to the next.
const CELL_WIDTH: u32 = 5;
const STEP_COLUMNS: u32 = CELL_WIDTH + 1;
/// The steps the tour drags a note on.
const STEPS_DRAGGED: u32 = 2;
/// The drawing's top left corner, where no cell is.
const CORNER: (u32, u32) = (0, 0);
/// The middle of a character, where a click lands.
const MIDDLE: f64 = 0.5;

/// A note the roll draws as a box: its line, and the columns it reaches from and to.
#[derive(Deserialize)]
struct UiDrawnNote {
    line: u32,
    left: f64,
    right: f64,
}

/// A line the roll draws at the left of a step: the column it runs through, and the lines of text it runs down from
/// and to.
#[derive(Deserialize)]
struct UiDrawnEdge {
    column: u32,
    top: u32,
    bottom: u32,
}

/// The drawing's lines and notes as the door read them after a press.
#[derive(Deserialize)]
pub(crate) struct UiDrawn {
    pub(crate) lines: Vec<String>,
    notes: Vec<UiDrawnNote>,
    edges: Vec<UiDrawnEdge>,
}

impl UiDrawn {
    /// Whether a note is drawn over a character.
    fn is_note_at(&self, (line, column): (u32, u32)) -> bool {
        let middle = f64::from(column) + MIDDLE;
        self.notes
            .iter()
            .any(|note| note.line == line && note.left <= middle && middle < note.right)
    }

    /// How many columns the notes of a line reach across, and the last column a note reaches into.
    fn note_reach(&self, line: u32) -> (f64, Option<u32>) {
        let on_line = self.notes.iter().filter(|note| note.line == line);
        let across = on_line.clone().map(|note| note.right - note.left).sum();
        let last = on_line.map(|note| (note.right - MIDDLE).floor() as u32).max();
        (across, last)
    }

    /// Whether a step's line runs through a column of a line of text that holds more than blanks, as a pitch row
    /// does and a rule's line, drawn as a shape alone, does not.
    fn has_edge_at(&self, line: u32, column: u32) -> bool {
        let is_written = self.lines.get(line as usize).is_some_and(|text| !text.trim().is_empty());
        let runs_through =
            |edge: &UiDrawnEdge| edge.column == column && (edge.top..=edge.bottom).contains(&line);
        is_written && self.edges.iter().any(runs_through)
    }

    /// The first column of an empty cell of a pitch row with room for the tour's drag after it: a run of a cell's
    /// width of spaces after a step's line, with no note drawn on the row.
    fn empty_cell(&self) -> Option<(u32, u32)> {
        let blank = " ".repeat(CELL_WIDTH as usize);
        (0..).zip(&self.lines).find_map(|(line, text)| {
            let characters: Vec<char> = text.chars().collect();
            let has_note = self.notes.iter().any(|note| note.line == line);
            let at = (1..characters.len()).find(|at| {
                let cell: String = characters.iter().skip(*at).take(CELL_WIDTH as usize).collect();
                cell == blank && self.has_edge_at(line, *at as u32 - 1)
            })?;
            let room = at + (STEPS_DRAGGED * 2 * STEP_COLUMNS) as usize <= characters.len();
            (!has_note && room).then(|| (line, u32::try_from(at).unwrap_or_default()))
        })
    }
}

/// A press on the drawing at a character, let go at another; the drawing after.
pub(crate) fn drag(tour: &mut UiTour, from: (u32, u32), to: (u32, u32)) -> UiDrawn {
    tour.ask(&UiDoorStep::DragDrawing { from, to })
}

/// On a pattern's Roll: a note clicked onto an empty cell, dragged on by its body and stretched by its right edge, each
/// seen in the drawing, then all taken back.
pub(crate) fn the_roll_takes_a_note_dragged_and_stretched_by_the_mouse(tour: &mut UiTour) {
    let drawn = drag(tour, CORNER, CORNER);
    let Some((line, column)) = drawn.empty_cell() else {
        tour.fault(format!("the Roll draws no empty cell to click: {:#?}", drawn.lines));
        return;
    };
    let clicked = drag(tour, (line, column), (line, column));
    let problem = format!("a click on the empty cell at {line}, {column} draws no note there");
    tour.expect(clicked.is_note_at((line, column)), problem);
    let moved_to = column + STEPS_DRAGGED * STEP_COLUMNS;
    let moved = drag(tour, (line, column), (line, moved_to));
    tour.expect(!moved.is_note_at((line, column)), "the note dragged on still starts where it was");
    tour.expect(
        moved.is_note_at((line, moved_to)),
        "the note dragged on is not drawn where let go",
    );
    let (before, last) = moved.note_reach(line);
    let end = last.unwrap_or(moved_to);
    let (after, _) = drag(tour, (line, end), (line, end + STEP_COLUMNS)).note_reach(line);
    tour.expect(
        after > before,
        format!("the note's right edge dragged a step on reaches {after} columns, not more than {before}"),
    );
    tour.press(&[UNDO, UNDO, UNDO]);
}

/// On a pattern's Roll, its picture on each glass color in turn, silent and while the pattern is listened to, the
/// glass back on its first color after.
pub(crate) fn the_roll_shows_on_every_glass_silent_and_listened_to(tour: &mut UiTour) {
    for glass in 0..UiGlassColor::ALL.len() {
        tour.picture_named(&format!("roll_glass_{glass}"));
        tour.press(&[LISTEN]);
        tour.picture_named(&format!("roll_listening_glass_{glass}"));
        tour.press(&[LISTEN, NEXT_GLASS]);
    }
}
