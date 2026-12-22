// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's piano roll: the line of its steps on screen, a row a pitch with a cell a step, the rules between
//! octaves, and the line describing the cursor's step under it; lays it out to keep the cursor in sight, and finds the cell under a character.

use llamatron_math::constants::units::HALVES;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::step_description::step_description;
use llamatron_strings::marks;

use crate::drawn::{Drawing, LineKind};
use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::header::{places_line, steps_shown_text};
use crate::pattern::scroll::{
    scroll_top_pitch, visible_pitches, visible_step_count, PitchSpan, RollTop,
};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{
    CellEdge, CellKind, LabelKind, RollCell, RollRow, RuledLineKind, CELL_DOTS,
};
use crate::roll_grid::{RollGrid, RollPart, RollSpot};
use crate::text::Text;
use crate::{fit, Styles, SPACE};

/// The lines of the piano roll's body besides its pitch rows: the line of the steps on screen, the rules and step
/// numbers around them, and the line describing the cursor's step.
const LINES_AROUND_ROWS: usize = 6;
/// The lines between a grid and the line under it that describes the cursor's step.
const LINES_AFTER_GRID: usize = 2;

/// A cell of the roll: its pitch and step, the cursor's step where the cursor is on its row, and whether its pitch is
/// in the pattern's range.
#[derive(Clone, Copy)]
struct RollStep {
    pitch: i64,
    step: usize,
    cursor_step: Option<usize>,
    in_range: bool,
}

/// The steps on screen, from the first to before the last, the steps that start a beat, and the cursor's pitch.
struct VisibleSteps {
    first: usize,
    last: usize,
    beats: BeatSteps,
    cursor_pitch: i64,
}

/// The dots across a part of a step fills, rounded to the nearest dot, but never to none or to the whole cell.
fn filled_dots(part: Rational) -> u32 {
    let twice = HALVES as i128;
    let dots = (part.numerator() * i128::from(CELL_DOTS) * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (dots as u32).clamp(1, CELL_DOTS - 1)
}

/// Lines with the line that describes the cursor's step under them, a blank line between where there is room.
fn append_description(mut lines: Vec<Text>, said: &str, room: Size) -> Vec<Text> {
    let fitted = fit(said, room.width.saturating_sub(1));
    let description = Text::styled(&format!("{SPACE}{fitted}"), Styles::BOLD);
    if lines.len() + LINES_AFTER_GRID <= room.height {
        lines.push(Text::default());
    }
    lines.push(description);
    lines
}

/// A roll's pitch rows and the cursor's in a body of a height, a drum's opening on the octave the drum is played in.
fn pitch_span<'r>(
    roll: &Roll<'_>,
    (rows, pitch): (&'r [i64], i64),
    height: usize,
) -> PitchSpan<'r> {
    let room = height.saturating_sub(LINES_AROUND_ROWS).max(1);
    PitchSpan { rows, pitch, room, opening: roll.drum_octave().map(|octave| octave.start) }
}

impl<'a> PatternDrawing<'a> {
    /// The drawing with its cursor's step held to the pattern, its pitch placed, and scrolled to show both in a body of
    /// a size.
    pub fn roll_laid_out(&self, body: Size) -> PatternDrawing<'a> {
        let roll = self.roll();
        let count = roll.pattern.step_count() as usize;
        let mut laid = *self;
        laid.cursor.step = self.cursor_step(count);
        let steps_shown = visible_step_count(body.width, laid.label_width(&self.rows(), &roll));
        laid.scroll.first_step = laid.shown_steps(count, steps_shown).0;
        let rows = roll.rows();
        let pitch = roll.cursor_pitch(laid.cursor.pitch, &rows);
        laid.cursor.pitch = Some(pitch);
        let span = pitch_span(&roll, (&rows, pitch), body.height);
        laid.scroll.roll_top = RollTop::Pitch(scroll_top_pitch(laid.scroll.roll_top, &span));
        laid
    }

    /// The piano roll in a body of a size, with the line describing the cursor's step under it, its lines rows that
    /// notes stand on as bars.
    pub fn roll_body(&self, body: Size) -> PageImage {
        let (mut lines, grid) = self.roll_drawn(body);
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(&mut map));
        let said = step_description(&self.roll(), self.scope.song(), self.cursor.step);
        let mut drawing = Drawing::from_lines(&append_description(lines, &said, body));
        drawing.line_kind = LineKind::NoteRow;
        grid.add_shapes(&mut drawing, above);
        PageImage { drawing, map: map.below(above) }
    }

    /// The cell of the piano roll a window draws at a line and a dot across of its drawing, in the room it has; none
    /// where no cell is drawn there, such as a label or a rule.
    pub fn roll_spot(&self, body: Size, line: usize, x: u32) -> Option<RollSpot> {
        let (header, grid) = self.roll_drawn(body);
        grid.cell_at(line.checked_sub(header.len())?, x)
    }

    /// The cell of the piano roll a drag of a note stands on at a line and a dot across of its drawing, in the room the
    /// window has: the cell drawn there, else past the steps drawn the step next beyond them; none past the pattern's
    /// steps.
    pub fn roll_drag_spot(&self, body: Size, line: usize, x: u32) -> Option<RollSpot> {
        let (header, grid) = self.roll_drawn(body);
        let spot = grid.drag_cell_at(line.checked_sub(header.len())?, x)?;
        (spot.step < self.roll().pattern.step_count() as usize).then_some(spot)
    }

    fn pitch_row(&self, roll: &Roll<'_>, pitch: i64, window: &VisibleSteps) -> RollPart {
        let (first, last, beats) = (window.first, window.last, &window.beats);
        let on_row = pitch == window.cursor_pitch;
        let in_range = roll.in_range(pitch);
        let step = self.cursor.step;
        let label_kind = if on_row {
            LabelKind::Bold
        } else if in_range && roll.is_degree(pitch) {
            LabelKind::Plain
        } else {
            LabelKind::Dim
        };
        let cursor_step = on_row.then_some(step);
        let steps = (first..last)
            .map(|each| {
                let at = RollStep { pitch, step: each, cursor_step, in_range };
                let (edge, cell) = step_cell(roll, &at, first);
                (each, edge, cell)
            })
            .collect();
        RollPart::Pitch(RollRow {
            pitch,
            label: roll.row_label(pitch),
            label_kind,
            steps,
            beats: beats.clone(),
            starts_an_octave: roll.starts_an_octave(pitch),
            is_outside_drum_octave: roll
                .drum_octave()
                .is_some_and(|octave| !octave.contains(&pitch)),
        })
    }

    /// The line of the steps on screen over the piano roll, and its grid in the room a window has.
    fn roll_drawn(&self, body: Size) -> (Vec<Text>, RollGrid) {
        let Size { width, height } = body;
        let roll = self.roll();
        let rows = roll.rows();
        let pitch = roll.cursor_pitch(self.cursor.pitch, &rows);
        let label_width = self.label_width(&self.rows(), &roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) = self.shown_steps(count, visible_step_count(width, label_width));
        let span = pitch_span(&roll, (&rows, pitch), height);
        let pitches = visible_pitches(self.scroll.roll_top, &span);
        let beats = BeatSteps::of(roll.pattern, self.scope);
        let lines = vec![places_line(&[steps_shown_text(count, first, last)], width)];
        let window = VisibleSteps { first, last, beats: beats.clone(), cursor_pitch: pitch };
        let mut parts = vec![
            RollPart::Rule(RuledLineKind::Top),
            RollPart::StepNumbers,
            RollPart::Rule(RuledLineKind::Heading),
        ];
        parts.extend(pitches.iter().map(|each| self.pitch_row(&roll, *each, &window)));
        parts.push(RollPart::Rule(RuledLineKind::Bottom));
        let keyswitched = (first..last).filter(|step| roll.switches_keys(*step)).collect();
        (lines, RollGrid { parts, first, last, beats, keyswitched, label_width })
    }
}

/// How many dots across a note's cell on a step fills: its last cell only as much of a step as the note lasts there.
fn note_dots(roll: &Roll<'_>, start: usize, step: usize) -> u32 {
    if step == start + roll.note_span(start) - 1 {
        roll.partial_cell(start).map_or(CELL_DOTS, filled_dots)
    } else {
        CELL_DOTS
    }
}

/// The mark on a note's first cell: a grab's, else its accidental where the rows are degrees alone.
fn note_mark(roll: &Roll<'_>, start: usize) -> Option<String> {
    if roll.grabs(start) {
        Some(marks::MSG_GRAB_NOTE_MARK.to_string())
    } else if roll.is_accidental_marked() {
        roll.accidental_symbol(start).map(str::to_string)
    } else {
        None
    }
}

/// A cell of the roll on a step and the edge before it, the first step on screen being `first`.
fn step_cell(roll: &Roll<'_>, at: &RollStep, first: usize) -> (CellEdge, RollCell) {
    let RollStep { step, cursor_step, in_range, .. } = *at;
    let selected = cursor_step == Some(step);
    let start = roll.covering.get(&step).copied();
    let covered = start.and_then(|start| covered_cell(roll, at, start));
    let Some(cell) = covered else {
        let kind = if selected || in_range { CellKind::Empty } else { CellKind::OutOfRange };
        return (CellEdge::Divider, RollCell::of(kind, selected));
    };
    let is_inside = start.is_some_and(|start| start < step) && step > first;
    (if is_inside { CellEdge::Covered } else { CellEdge::Divider }, cell)
}

/// A cell a note starting on a step covers, where its pitch is the note's or one of its chord's other notes; none on
/// any other pitch.
fn covered_cell(roll: &Roll<'_>, at: &RollStep, start: usize) -> Option<RollCell> {
    let RollStep { pitch, step, cursor_step, .. } = *at;
    let selected = cursor_step == Some(step);
    let dots = note_dots(roll, start, step);
    let kind = if roll.pitch_of(start) == Some(pitch) {
        if roll.is_root_moved_or_omitted(start) {
            CellKind::Hollow
        } else {
            CellKind::Note
        }
    } else if roll.ghost_pitches(start).contains(&pitch) {
        CellKind::Ghost
    } else {
        return None;
    };
    let is_marked = start == step && kind != CellKind::Ghost;
    let mark = if is_marked { note_mark(roll, start) } else { None };
    Some(RollCell { kind, mark, start: Some(start), dots, selected })
}
