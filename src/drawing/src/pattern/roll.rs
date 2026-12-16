// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's piano roll: its header, a row a pitch with a cell a step, the rules between octaves, and the line
//! describing the cursor's step under it; lays it out to keep the cursor in sight, and finds the cell under a character.

use llamatron_math::constants::units::{HALVES, PAIR};
use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::notes::{note_span, partial_cell};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::step_description::step_description;
use llamatron_model::pages::pattern_header::PatternHeaderCells;
use llamatron_strings::marks;

use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::header::header_lines;
use crate::pattern::scroll::{scroll_top_pitch, visible_pitches, visible_step_count, PitchSpan};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{
    CellEdge, CellKind, LabelKind, RollCell, RollRow, RuledLine, RuledLineKind, CELL_WIDTH,
};
use crate::roll_grid::{RollGrid, RollPart, RollSpot};
use crate::text::Text;
use crate::{fit, Styles, SPACE};

/// The lines of the piano roll's body besides its pitch rows.
const LINES_AROUND_ROWS: usize = 7;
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

/// Rounds to the nearest column, but never to none or to the whole cell.
fn filled_columns(part: Rational) -> usize {
    let twice = HALVES as i128;
    let columns = (part.numerator() * CELL_WIDTH as i128 * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (columns as usize).clamp(1, CELL_WIDTH - 1)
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

/// The pitch rows' room in a body of a height.
fn pitch_room(height: usize) -> usize {
    height.saturating_sub(LINES_AROUND_ROWS).max(1)
}

fn rule(kind: RuledLineKind, window: &VisibleSteps, boxed: Option<usize>) -> RollPart {
    RollPart::Rule(RuledLine {
        kind,
        first: window.first,
        last: window.last,
        beats: window.beats.clone(),
        boxed,
        joints: true,
    })
}

impl<'a> PatternDrawing<'a> {
    /// The drawing with its cursor's step held to the pattern, its pitch placed, and scrolled to show both in a body of
    /// a size.
    pub fn roll_laid_out(&self, body: Size) -> PatternDrawing<'a> {
        let roll = self.roll();
        let count = roll.pattern.step_count() as usize;
        let mut laid = *self;
        laid.cursor.step = self.cursor_step(count);
        let steps_shown = visible_step_count(body.width, laid.label_width(&roll));
        laid.scroll.first_step = laid.shown_steps(count, steps_shown).0;
        let rows = roll.rows();
        let pitch = roll.cursor_pitch(laid.cursor.pitch, &rows);
        laid.cursor.pitch = Some(pitch);
        let span = PitchSpan { rows: &rows, pitch, room: pitch_room(body.height) };
        laid.scroll.top_pitch = Some(scroll_top_pitch(laid.scroll.top_pitch, &roll, &span));
        laid
    }

    /// The piano roll in a body of a size, the step sounding where one is, with the line describing the cursor's step
    /// under it.
    pub fn roll_body(&self, body: Size, sounding: Option<usize>) -> PageImage {
        let (mut lines, mut grid) = self.roll_drawn(body);
        grid.sounding = sounding;
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(&mut map));
        let said = step_description(&self.roll(), self.scope.song(), self.cursor.step);
        PageImage { lines: append_description(lines, &said, body), map: map.below(above) }
    }

    /// The cell of the piano roll a window draws at a line and a column of its drawing, in the room it has; none where
    /// no cell is drawn there, such as a label or a rule.
    pub fn roll_spot(&self, body: Size, line: usize, column: usize) -> Option<RollSpot> {
        let (header, grid) = self.roll_drawn(body);
        grid.cell_at(line.checked_sub(header.len())?, column)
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
                let (edge, cell) =
                    step_cell(roll, &RollStep { pitch, step: each, cursor_step, in_range });
                (each, edge, cell)
            })
            .collect();
        let last_edge = if on_row && (last == step || last == step + 1) {
            CellEdge::Cursor
        } else {
            CellEdge::Divider
        };
        RollPart::Pitch(RollRow {
            pitch,
            label: roll.row_label(pitch),
            label_kind,
            steps,
            beats: beats.clone(),
            last_edge,
        })
    }

    /// The header over the piano roll, and its grid in the room a window has, no step sounding.
    fn roll_drawn(&self, body: Size) -> (Vec<Text>, RollGrid) {
        let Size { width, height } = body;
        let roll = self.roll();
        let rows = roll.rows();
        let pitch = roll.cursor_pitch(self.cursor.pitch, &rows);
        let label_width = self.label_width(&roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) = self.shown_steps(count, visible_step_count(width, label_width));
        let span = PitchSpan { rows: &rows, pitch, room: pitch_room(height) };
        let pitches = visible_pitches(self.scroll.top_pitch, &roll, &span);
        let beats = BeatSteps::of(roll.pattern, self.scope);
        let step = self.cursor.step;
        let boxed_beside = |pitches: &[i64]| pitches.contains(&pitch).then_some(step);
        let cells = PatternHeaderCells::new(self.scope, self.name);
        let extra = vec![cells.scale_text(), cells.entry_size_cell()];
        let lines = header_lines(&cells, width, (first, last), extra);
        let window = VisibleSteps { first, last, beats: beats.clone(), cursor_pitch: pitch };
        let mut parts = vec![
            rule(RuledLineKind::Top, &window, None),
            RollPart::StepNumbers,
            rule(RuledLineKind::Heading, &window, boxed_beside(&pitches[..1])),
        ];
        for (place, each) in pitches.iter().enumerate() {
            parts.push(self.pitch_row(&roll, *each, &window));
            if roll.starts_an_octave(*each) && place + 1 < pitches.len() {
                let beside = boxed_beside(&pitches[place..place + PAIR]);
                parts.push(rule(RuledLineKind::Inner, &window, beside));
            }
        }
        let beside_last = boxed_beside(&pitches[pitches.len() - 1..]);
        parts.push(rule(RuledLineKind::Bottom, &window, beside_last));
        let keyswitched = (first..last).filter(|step| roll.switches_keys(*step)).collect();
        let sounding = None;
        (lines, RollGrid { parts, first, last, beats, sounding, keyswitched, label_width })
    }
}

/// How many columns a note's cell on a step fills: its last cell only as much of a step as the note lasts there.
fn note_columns(roll: &Roll<'_>, start: usize, step: usize) -> usize {
    if step == start + note_span(roll.pattern, start, roll.step_size) - 1 {
        partial_cell(roll.pattern, start, roll.step_size).map_or(CELL_WIDTH, filled_columns)
    } else {
        CELL_WIDTH
    }
}

/// The mark on a note's first cell: a grab's, else its accidental where the pattern plays in no scale.
fn note_mark(roll: &Roll<'_>, start: usize) -> Option<String> {
    if roll.grabs(start) {
        Some(marks::MSG_GRAB_NOTE_MARK.to_string())
    } else if roll.scale.is_none() {
        roll.accidental_symbol(start).map(str::to_string)
    } else {
        None
    }
}

fn step_cell(roll: &Roll<'_>, at: &RollStep) -> (CellEdge, RollCell) {
    let RollStep { step, cursor_step, in_range, .. } = *at;
    let start = roll.covering.get(&step).copied();
    let plain_edge = if cursor_step.is_some_and(|cursor| step == cursor || step == cursor + 1) {
        CellEdge::Cursor
    } else {
        CellEdge::Divider
    };
    let selected = cursor_step == Some(step);
    let covered = start.and_then(|start| covered_cell(roll, at, (start, plain_edge)));
    covered.unwrap_or_else(|| {
        let kind = if selected || in_range { CellKind::Empty } else { CellKind::OutOfRange };
        (plain_edge, RollCell::of(kind, selected))
    })
}

/// A cell a note starting on a step covers, with the edge before it, where its pitch is the note's or one of its
/// chord's ghosts; none on any other pitch.
fn covered_cell(
    roll: &Roll<'_>,
    at: &RollStep,
    (start, plain_edge): (usize, CellEdge),
) -> Option<(CellEdge, RollCell)> {
    let RollStep { pitch, step, cursor_step, .. } = *at;
    let selected = cursor_step == Some(step);
    let columns = note_columns(roll, start, step);
    if roll.pitch_of(start) == Some(pitch) {
        let hollow = roll.is_root_moved_or_omitted(start);
        let (edge, mark) = match (start == step, hollow) {
            (true, _) => (plain_edge, note_mark(roll, start)),
            (false, true) => (CellEdge::Hollow, None),
            (false, false) => (CellEdge::Note, None),
        };
        return Some((edge, RollCell { kind: CellKind::Note, mark, hollow, columns, selected }));
    }
    roll.ghost_pitches(start).contains(&pitch).then(|| {
        let edge = if start == step { plain_edge } else { CellEdge::Ghost };
        (edge, RollCell { kind: CellKind::Ghost, mark: None, hollow: false, columns, selected })
    })
}
