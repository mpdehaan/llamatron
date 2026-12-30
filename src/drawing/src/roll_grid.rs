// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's piano roll: its rules, its row of bars and chords, its step numbers and its rows as text,
//! and its lines, shaded rows, notes, drag handles, cursor and where the play head can be as shapes over the text.

use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::{BeatSteps, MeterPlace};
use llamatron_model::objects::pattern::note_settings::NoteSettings;

use crate::drawn::{Dot, DotArea, Drawing, Primitive, Role, RoleRun, DOTS_ACROSS, DOTS_DOWN};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::note_bar::{corner_signs, glide_line, note_bar, tie_arc, tied_bar};
use crate::pattern::chord_row::ChordRow;
use crate::pattern_grid::{
    line_middle, roll_row_line, row_down, spans_around, step_numbers_line, CellKind, CoveringNote,
    PatternGridWidths, RollRow, RuledLineKind, StepColumns, StepSpan, CELL_DOTS, CELL_WIDTH,
};
use crate::text::{cell_width, Text};
use crate::SPACE;

/// The dots a note's box leaves blank on each side inside the steps and the row it sounds on, so that two notes side
/// by side or one above the other stand apart.
const NOTE_INSET_DOTS: u32 = 1;
/// The parts of a step a drag area reaches either side of a note's right edge: a quarter step each way (3288).
const QUARTERS_OF_A_STEP: u32 = 4;

/// A note as it is on a row on screen: the step it starts on, its last step on screen, the dots across from the line at
/// its first step's left to as far as it sounds, the dots across where a tied step of it meets the step before, the
/// role of its bars, and what they tell of its settings.
struct RollNoteBox {
    start: usize,
    last: usize,
    left: u32,
    right: u32,
    ties: Vec<u32>,
    role: Role,
    settings: NoteSettings,
}

/// The area of a note from a dot across to another on a row drawn at a line, inset from its steps and its row, never
/// less than a dot wide.
fn note_area((left, right): (u32, u32), line: u32) -> DotArea {
    DotArea {
        left: left + NOTE_INSET_DOTS,
        top: line * DOTS_DOWN + NOTE_INSET_DOTS,
        width: (right - left).saturating_sub(2 * NOTE_INSET_DOTS).max(1),
        height: DOTS_DOWN - 2 * NOTE_INSET_DOTS,
    }
}

impl RollNoteBox {
    /// The areas of the note's bars on a row drawn at a line: one from its start to its first tied step, and one for each
    /// tied step.
    fn bar_areas(&self, line: u32) -> Vec<DotArea> {
        let lefts = std::iter::once(self.left).chain(self.ties.iter().copied());
        let rights = self.ties.iter().copied().chain(std::iter::once(self.right));
        lefts.zip(rights).map(|across| note_area(across, line)).collect()
    }

    /// The note's bars on a row drawn at a line, the first with the cuts of its ratchet.
    fn bars(&self, line: u32) -> Vec<Primitive> {
        let bar = |(place, area)| match place {
            0 => note_bar(area, &self.settings, self.role),
            _ => tied_bar(area, &self.settings, self.role),
        };
        self.bar_areas(line).into_iter().enumerate().map(bar).collect()
    }

    /// The arcs under the places where the note's tied steps meet, on a row drawn at a line.
    fn tie_arcs(&self, line: u32) -> Vec<Primitive> {
        let areas = self.bar_areas(line);
        areas.windows(PAIR).map(|pair| tie_arc(pair[0], pair[1])).collect()
    }

    /// The signs at the corners of the note on a row drawn at a line; none on one of a chord's other notes, whose
    /// settings are its chord's.
    fn signs(&self, line: u32) -> Vec<Primitive> {
        match self.role {
            Role::ChordNote => Vec::new(),
            _ => corner_signs(note_area((self.left, self.right), line), &self.settings),
        }
    }

    /// The dots across a drag of the note's length starts from: a reach either side of its right edge, inside the grid.
    fn drag_span(&self, reach: DragReach) -> std::ops::Range<u32> {
        self.right.saturating_sub(reach.dots)..(self.right + reach.dots).min(reach.grid_end)
    }

    /// The note's drag handle on a row drawn at a line: its drag area, the row's height.
    fn handle(&self, line: u32, reach: DragReach) -> Primitive {
        let span = self.drag_span(reach);
        let top = line * DOTS_DOWN;
        let area =
            DotArea { left: span.start, top, width: span.end - span.start, height: DOTS_DOWN };
        Primitive::Handle { area }
    }
}

/// The dots either side of a note's right edge that a drag of its length starts from, and the last dot of the grid's
/// frame, which no drag area goes past, so that a grid as wide as its room is no wider with a note at its end.
#[derive(Clone, Copy)]
struct DragReach {
    dots: u32,
    grid_end: u32,
}

/// A line of the piano roll: the frame's top, drawn as a shape over a blank line; the bars and the chords under the
/// pattern; the step numbers; or a pitch's row.
pub enum RollPart {
    Top,
    Chords(ChordRow),
    StepNumbers,
    Pitch(RollRow),
}

/// A note that glides into the next: the step each starts on and the row each is written on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollGlide {
    pub from: (usize, i64),
    pub to: (usize, i64),
}

/// `first` to `last` are the steps on screen, and `first_row` the highest pitch row on screen of `row_count`.
pub struct RollGrid {
    pub parts: Vec<RollPart>,
    pub first: usize,
    pub last: usize,
    pub first_row: usize,
    pub row_count: usize,
    pub beats: BeatSteps,
    pub glides: Vec<RollGlide>,
    pub label_width: usize,
}

/// Where on a note's cell a character of the roll is: on its body, or on its right edge (its last column or the divider
/// after it), which a note's length is dragged by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollGrip {
    Body,
    RightEdge,
}

/// The cell of the piano roll drawn under a dot: its pitch, its step, how far across the step the dot is, from 0 at the
/// step's start to 1 at its end, and where on the cell it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollSpot {
    pub pitch: i64,
    pub step: usize,
    pub across: Rational,
    pub grip: RollGrip,
}

impl RollGrid {
    /// The cell drawn at a line of the grid, from its top, and a dot across, from its left; none over the pitches' rows
    /// or on a label. Inside a note's drag area it is the note's last cell, by its right edge (3288).
    pub fn cell_at(&self, line: usize, x: u32) -> Option<RollSpot> {
        let RollPart::Pitch(row) = self.parts.get(line)? else { return None };
        let reach = self.drag_reach();
        let edge = self.notes_of(row).into_iter().find(|note| note.drag_span(reach).contains(&x));
        let spot = |step: usize, grip: RollGrip| RollSpot {
            pitch: row.pitch,
            step,
            across: self.part_across(step, x),
            grip,
        };
        if let Some(note) = edge {
            return Some(spot(note.last, RollGrip::RightEdge));
        }
        let columns = self.columns();
        let spans = |step: &usize| {
            let left = columns.line_dot(*step);
            left.is_some_and(|left| (left..left + columns.step_dots()).contains(&x))
        };
        let step = (self.first..self.last).find(spans)?;
        Some(spot(step, RollGrip::Body))
    }

    /// How far across a step a dot is, from 0 at its start and before it to 1 at its end and past it.
    fn part_across(&self, step: usize, x: u32) -> Rational {
        let columns = self.columns();
        let left = columns.line_dot(step).unwrap_or_default();
        let step_dots = columns.step_dots();
        Rational::new(x.saturating_sub(left).min(step_dots).into(), step_dots.into())
    }

    /// The cell a drag of a note stands on at a line of the grid and a dot across: the cell drawn there, else on a
    /// pitch's row past the steps on screen the step just after them, or before them the step just before them, so
    /// that a drag goes on beyond what the roll shows; none off the pitches' rows.
    pub fn drag_cell_at(&self, line: usize, x: u32) -> Option<RollSpot> {
        if let Some(spot) = self.cell_at(line, x) {
            return Some(spot);
        }
        let RollPart::Pitch(row) = self.parts.get(line)? else { return None };
        let columns = self.columns();
        let step = if x >= columns.line_dot(self.last)? {
            self.last
        } else if x < columns.line_dot(self.first)? {
            self.first.checked_sub(1)?
        } else {
            return None;
        };
        let across = Rational::whole(1);
        Some(RollSpot { pitch: row.pitch, step, across, grip: RollGrip::Body })
    }

    /// How far a drag of a note's length reaches from its right edge: a quarter step (3288).
    fn drag_reach(&self) -> DragReach {
        let columns = self.columns();
        DragReach {
            dots: columns.step_dots() / QUARTERS_OF_A_STEP,
            grid_end: (columns.right_column() as u32 + 1) * DOTS_ACROSS - 1,
        }
    }

    /// Where the grid's steps stand across.
    fn columns(&self) -> StepColumns<'_> {
        StepColumns {
            span: StepSpan { first: self.first, last: self.last, beats: &self.beats },
            widths: PatternGridWidths::with_label(self.label_width),
        }
    }

    fn cell_column(&self, step: usize) -> Option<usize> {
        self.columns().cell_column(step)
    }

    fn part_line(&self, part: &RollPart) -> Text {
        let columns = self.columns();
        match part {
            RollPart::Top => Text::plain(&SPACE.repeat(columns.right_column() + 1)),
            RollPart::Chords(row) => row.line(&columns),
            RollPart::StepNumbers => step_numbers_line(columns.span, columns.widths),
            RollPart::Pitch(row) => roll_row_line(row, self.label_width),
        }
    }

    /// The notes of a row drawn at a line as bars, each note as long as it sounds on screen, and the role of each mark on
    /// a solid note.
    fn add_notes(&self, drawing: &mut Drawing, line: u32, row: &RollRow) {
        let reach = self.drag_reach();
        for note in self.notes_of(row) {
            drawing.primitives.extend(note.bars(line));
            drawing.primitives.push(note.handle(line, reach));
        }
        for (step, _, cell) in &row.steps {
            let (Some(mark), CellKind::Note) = (&cell.mark, cell.kind) else { continue };
            let Some(column) = self.cell_column(*step) else { continue };
            let column = (column + cell.mark_column()) as u32;
            let width = cell_width(mark) as u32;
            drawing.runs.push(RoleRun { line, column, width, role: Role::OnNote });
        }
    }

    /// The notes on a row as they are on screen: each run of cells one note covers, from the line at its first step's
    /// left to as far as it sounds in its last step.
    fn notes_of(&self, row: &RollRow) -> Vec<RollNoteBox> {
        let columns = self.columns();
        let mut notes: Vec<RollNoteBox> = Vec::new();
        for (step, _, cell) in &row.steps {
            let (Some(role), Some(covering)) = (cell.kind.note_role(), cell.note) else { continue };
            let CoveringNote { start, settings, is_tied } = covering;
            let Some(left) = columns.line_dot(*step) else { continue };
            let right = left + cell.dots * columns.step_dots() / CELL_DOTS;
            match notes.last_mut() {
                Some(note) if note.start == start && note.role == role => {
                    note.right = right;
                    note.last = *step;
                    note.ties.extend(is_tied.then_some(left));
                }
                _ => {
                    let (last, ties) = (*step, Vec::new());
                    notes.push(RollNoteBox { start, last, left, right, ties, role, settings });
                }
            }
        }
        notes
    }

    /// The lines of the notes that glide into the next, from the end of the one to the start of the other, where both
    /// start on screen; a note on a row out of view is taken to be at the row nearest to it.
    fn glide_lines(&self, rows: &[(u32, &RollRow)]) -> Vec<Primitive> {
        let columns = self.columns();
        let line_of = |pitch: i64| {
            let on_row = rows.iter().find(|(_, row)| row.pitch <= pitch).or(rows.last());
            on_row.map(|(line, _)| *line)
        };
        let glide_line_of = |glide: &RollGlide| {
            let (start, pitch) = glide.from;
            let (line, row) = rows.iter().find(|(_, row)| row.pitch == pitch)?;
            let note = self.notes_of(row).into_iter().find(|note| note.start == start)?;
            let to = Dot {
                x: columns.cell_column(glide.to.0).and(columns.line_dot(glide.to.0))?,
                y: line_middle(line_of(glide.to.1)?),
            };
            Some(glide_line(note_area((note.left, note.right), *line), to))
        };
        self.glides.iter().filter_map(glide_line_of).collect()
    }

    /// What is drawn over every note: the arcs of ties, the lines of glides and the signs at the notes' corners.
    fn add_note_marks(&self, drawing: &mut Drawing, rows: &[(u32, &RollRow)]) {
        let of_rows = rows
            .iter()
            .flat_map(|(line, row)| self.notes_of(row).into_iter().map(move |note| (*line, note)));
        let notes: Vec<(u32, RollNoteBox)> = of_rows.collect();
        let arcs = notes.iter().flat_map(|(line, note)| note.tie_arcs(*line));
        drawing.primitives.extend(arcs);
        drawing.primitives.extend(self.glide_lines(rows));
        let signs = notes.iter().flat_map(|(line, note)| note.signs(*line));
        drawing.primitives.extend(signs);
    }

    /// The steps of the rows shaded over which each row's pitch is a note of the chord under the pattern.
    fn add_chord_cells(&self, drawing: &mut Drawing, rows: &[(u32, &RollRow)]) {
        let columns = self.columns();
        for (line, row) in rows {
            let (cell_top, bottom) = row_down(*line);
            let on_screen = row.chord_steps.iter().filter_map(|steps| {
                let (first, last) = (steps.start.max(self.first), steps.end.min(self.last));
                let left = columns.line_dot(first).filter(|_| first < last)?;
                Some(DotArea {
                    left,
                    top: cell_top,
                    width: columns.line_dot(last)? - left,
                    height: bottom - cell_top,
                })
            });
            let boxes = on_screen.map(|area| Primitive::Box { area, role: Role::ChordCell });
            drawing.primitives.extend(boxes);
        }
    }

    /// The notes of a pattern compared with this one, where none of a row's own notes covers them.
    fn add_compared_notes(&self, drawing: &mut Drawing, rows: &[(u32, &RollRow)]) {
        let columns = self.columns();
        for (line, row) in rows {
            let on_screen = row.compared.iter().filter_map(|note| columns.dots_between(note));
            let boxes = on_screen.map(|dots| Primitive::Box {
                area: note_area((dots.start, dots.end), *line),
                role: Role::NoteBehind,
            });
            drawing.primitives.extend(boxes);
        }
    }

    /// The rows of a drum voice's roll outside its drum's octave shaded, those next to each other as one box.
    fn add_outside_rows(&self, drawing: &mut Drawing, rows: &[(u32, &RollRow)]) {
        let columns = self.columns();
        let is_outside = |(_, row): &(u32, &RollRow)| row.is_outside_drum_octave;
        let runs = rows.chunk_by(|one, next| is_outside(one) == is_outside(next));
        let boxes = runs.filter(|run| is_outside(&run[0])).map(|run| {
            let [first, last] = [run[0].0, run[run.len() - 1].0].map(row_down);
            columns.row_box((first.0, last.1), Role::OutsideRow)
        });
        drawing.primitives.extend(boxes);
    }

    /// Where a line of the grid ends, in dots down, the grid's top at a line of the drawing; none in a grid without it.
    fn part_foot(&self, top: u32, is_wanted: impl Fn(&RollPart) -> bool) -> Option<u32> {
        let line = self.parts.iter().position(is_wanted)?;
        Some(row_down(top + line as u32).1)
    }

    /// Where the row of bars and chords ends, in dots down, the grid's top at a line of the drawing; none in a grid
    /// without one.
    fn chords_foot(&self, top: u32) -> Option<u32> {
        self.part_foot(top, |part| matches!(part, RollPart::Chords(_)))
    }

    /// Where the step numbers end, in dots down, the grid's top at a line of the drawing: the top of the first pitch row.
    fn numbers_foot(&self, top: u32) -> Option<u32> {
        self.part_foot(top, |part| matches!(part, RollPart::StepNumbers))
    }

    /// The dot down from which the line at the left of a step is drawn: a bar's and the grid's two sides from its top;
    /// any other from under the row of bars and chords, whose text is over it.
    fn line_top(&self, step: usize, grid_top: u32, chords_foot: Option<u32>) -> u32 {
        let is_side = step == self.first || step == self.last;
        match chords_foot {
            Some(foot) if !is_side && self.beats.place(step) != MeterPlace::Bar => foot,
            _ => grid_top,
        }
    }

    /// The line at the left of each step, from the top its step gives it down to a dot, broken across each row on which
    /// a note covers it.
    fn add_step_lines(
        &self,
        drawing: &mut Drawing,
        (tops, bottom): (impl Fn(usize) -> u32, u32),
        rows: &[(u32, &RollRow)],
    ) {
        let columns = self.columns();
        for step in columns.line_steps() {
            let is_covered = |(_, row): &&(u32, &RollRow)| row.covers_line(step);
            let down = |(line, _): &(u32, &RollRow)| row_down(*line);
            let covered: Vec<(u32, u32)> = rows.iter().filter(is_covered).map(down).collect();
            let spans = spans_around((tops(step), bottom), &covered);
            drawing
                .primitives
                .extend(spans.into_iter().filter_map(|span| columns.step_line(step, span)));
        }
    }

    /// The name of the cursor's row and the number of its step lit, the grid's top at a line: the cells are not, so that a
    /// row shaded has one shade from end to end.
    fn add_cursor_labels(&self, drawing: &mut Drawing, top: u32, rows: &[(u32, &RollRow)]) {
        let above = self.chords_foot(top).unwrap_or_else(|| line_middle(top));
        let cursor = rows.iter().find_map(|(line, row)| Some((*line, row.cursor_step()?)));
        if let (Some(foot), Some((line, step))) = (self.numbers_foot(top), cursor) {
            let labels = self.columns().cursor_labels(step, row_down(line), (above, foot));
            drawing.primitives.extend(labels);
        }
    }

    /// The cursor's frame on a row between dots down, with the glass left clear inside it only where a note is drawn in the
    /// cell, so that an empty cell has its row's shade up to the frame; nothing where the cursor is on another row.
    fn cursor_frame(&self, row: &RollRow, down: (u32, u32)) -> Vec<Primitive> {
        let Some(step) = row.cursor_step() else { return Vec::new() };
        if row.has_note_at(step) {
            self.columns().cursor_frame(step, down)
        } else {
            self.columns().cursor_outline(step, down).into_iter().collect()
        }
    }

    /// The grid's rules from a line, its pitch rows on their lines: the frame, the lines under the bars and chords and
    /// under the step numbers, the step lines, and under each row but the last its line, or the octave's boundary under a
    /// row that starts one, over every shade. Every line but the frame's top is where one row ends and the next starts, so
    /// that every pitch row is as tall as any other.
    fn add_rules(&self, drawing: &mut Drawing, top: u32, rows: &[(u32, &RollRow)]) {
        let columns = self.columns();
        let end = top + self.parts.len() as u32;
        let (grid_top, bottom) = (line_middle(top), end * DOTS_DOWN);
        let heading = self.numbers_foot(top).map(|foot| (foot, RuledLineKind::Heading));
        let frame = [(grid_top, RuledLineKind::Top), (bottom, RuledLineKind::Bottom)].map(Some);
        let rules: Vec<_> = [frame[0], heading, frame[1]].into_iter().flatten().collect();
        columns.add_frame(drawing, &rules, (top, end));
        let chords_foot = self.chords_foot(top);
        drawing.primitives.extend(chords_foot.map(|foot| columns.across(foot, Role::GridLine)));
        let tops = |step| self.line_top(step, grid_top, chords_foot);
        self.add_step_lines(drawing, (tops, bottom), rows);
        let above_last = &rows[..rows.len().saturating_sub(1)];
        for (line, row) in above_last {
            let role = if row.starts_an_octave { Role::OctaveBoundary } else { Role::PitchLine };
            drawing.primitives.push(columns.across((line + 1) * DOTS_DOWN, role));
        }
    }

    /// The grid's shapes over its text, which is in a drawing from a line: the rows shaded, the cursor's row's name and
    /// its step's number lit, the rules, the notes as bars with their drag handles, the cursor's frame, the notes' ties,
    /// glides and signs, where the line of the moment playing can be, and which rows are on screen.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let rows: Vec<(u32, &RollRow)> = (top as u32..)
            .zip(&self.parts)
            .filter_map(|(line, part)| match part {
                RollPart::Pitch(row) => Some((line, row)),
                _ => None,
            })
            .collect();
        let (Some((first, _)), Some((last, _))) = (rows.first(), rows.last()) else { return };
        let shown = self.first_row..self.first_row + rows.len();
        drawing.play_head = self.columns().play_head_span((*first, *last));
        drawing.scrolled_rows = Some(self.columns().scrolled_rows(*first, shown, self.row_count));
        let top = top as u32;
        self.add_outside_rows(drawing, &rows);
        self.add_chord_cells(drawing, &rows);
        self.add_cursor_labels(drawing, top, &rows);
        self.add_rules(drawing, top, &rows);
        self.add_compared_notes(drawing, &rows);
        for (line, row) in &rows {
            self.add_notes(drawing, *line, row);
        }
        let frame = |(line, row): &(u32, &RollRow)| self.cursor_frame(row, row_down(*line));
        drawing.primitives.extend(rows.iter().flat_map(frame));
        self.add_note_marks(drawing, &rows);
        drawing.widen_to_shapes();
    }

    fn cursor_cell(&self, row: &RollRow, top: usize) -> Option<WidgetArea> {
        Some(WidgetArea {
            left: self.cell_column(row.cursor_step()?)?,
            top,
            size: Size { width: CELL_WIDTH, height: 1 },
        })
    }
}

impl RollGrid {
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for part in &self.parts {
            if let RollPart::Pitch(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.mark_cursor(area);
                }
            }
            lines.push(self.part_line(part));
        }
        lines
    }
}

#[cfg(test)]
mod tests {

    use std::collections::BTreeSet;

    use llamatron_strings::marks;

    use super::*;
    use crate::drawn::Dot;

    /// The roles of the lines the roll draws down between its steps, from the lightest to the heaviest.
    const STEP_LINE_ROLES: [Role; 4] =
        [Role::StepLine, Role::BeatLine, Role::GroupLine, Role::BarLine];
    use crate::pattern_grid::{CellEdge, LabelKind, RollCell};

    const FIRST: usize = 0;
    const LAST: usize = 4;
    const CURSOR_STEP: usize = 1;
    /// The step after the tests' note of two steps from the cursor's, whose line is the note's right edge.
    const AFTER_NOTE: usize = CURSOR_STEP + 2;
    const LABEL_WIDTH: usize = 8;
    /// A quarter of a cell's dots, by its count of quarters.
    const QUARTERS: u32 = 4;
    /// The line of the drawing the grid's first pitch row is on: under the frame's top and the step numbers.
    const PITCH_LINE: usize = 2;
    /// The degrees of an octave of the tests' rows, the lowest of each a multiple of it.
    const PER_OCTAVE: i64 = 7;
    /// A grid frame's sides, at its left and its right.
    const SIDES: usize = 2;
    /// What a note with no setting of its own tells.
    const PLAIN_SETTINGS: NoteSettings = NoteSettings {
        velocity: 100,
        probability: 100,
        ratchet: 1,
        is_accented: false,
        switches_keys: false,
        uses_draw: false,
    };

    /// A pitch row of the grid's four steps, its cells as given, the line before each cell inside a note covered.
    fn row_of(pitch: i64, cells: Vec<RollCell>) -> RollRow {
        let edge = |cell: &RollCell, step: usize| match cell.note {
            Some(note) if note.start < step => CellEdge::Covered,
            _ => CellEdge::Divider,
        };
        let steps = (FIRST..LAST).zip(cells).map(|(step, cell)| (step, edge(&cell, step), cell));
        RollRow {
            pitch,
            label: "C4".to_string(),
            label_kind: LabelKind::Plain,
            steps: steps.collect(),
            beats: BeatSteps::default(),
            starts_an_octave: pitch.rem_euclid(PER_OCTAVE) == 0,
            is_outside_drum_octave: false,
            chord_steps: Vec::new(),
            compared: Vec::new(),
        }
    }

    /// A grid of four steps and pitch rows, the cursor's step on the row that has it.
    fn roll_of_rows(rows: Vec<RollRow>) -> RollGrid {
        let mut parts = vec![RollPart::Top, RollPart::StepNumbers];
        parts.extend(rows.into_iter().map(RollPart::Pitch));
        RollGrid {
            parts,
            first: FIRST,
            last: LAST,
            first_row: 0,
            row_count: 1,
            beats: BeatSteps::default(),
            glides: Vec::new(),
            label_width: LABEL_WIDTH,
        }
    }

    /// A grid of four steps and one pitch row, its cells as given, the cursor's step on the row.
    fn roll_of(cells: Vec<RollCell>) -> RollGrid {
        roll_of_rows(vec![row_of(0, cells)])
    }

    /// The lines at the left of a step, whatever their role.
    fn step_lines_at(grid: &RollGrid, drawing: &Drawing, step: usize) -> Vec<(Dot, Dot)> {
        let x = line_of(grid, step);
        let all = STEP_LINE_ROLES.iter().flat_map(|role| drawing.lines_of(*role));
        all.filter(|(from, to)| from.x == x && to.x == x).collect()
    }

    #[test]
    fn the_rolls_frame_is_lines_around_it_and_under_its_step_numbers() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let drawing = shapes_of(&grid);
        let frame = drawing.lines_of(Role::GridFrame);
        let top = line_middle(0);
        let (heading, bottom) = lines_around_row();
        let sides: Vec<(u32, u32)> = frame
            .iter()
            .filter(|(from, to)| from.x == to.x)
            .map(|(from, to)| (from.y, to.y))
            .collect();
        assert_eq!(
            sides,
            vec![(top, bottom); SIDES],
            "the frame's two sides, from its top to its bottom"
        );
        let across: Vec<u32> =
            frame.iter().filter(|(from, to)| from.y == to.y).map(|(from, _)| from.y).collect();
        assert_eq!(
            across,
            vec![top, heading, bottom],
            "its top, the line under the step numbers and its foot"
        );
    }

    #[test]
    fn a_note_breaks_the_step_line_it_covers_and_leaves_the_others_whole() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let drawing = shapes_of(&grid);
        let (row_top, bottom) = lines_around_row();
        let top = line_middle(0);
        let whole = vec![(top, bottom)];
        let spans = |step: usize| -> Vec<(u32, u32)> {
            step_lines_at(&grid, &drawing, step).iter().map(|(from, to)| (from.y, to.y)).collect()
        };
        assert_eq!(spans(CURSOR_STEP), whole, "the line before the note runs whole");
        let broken = vec![(top, row_top)];
        assert_eq!(spans(CURSOR_STEP + 1), broken, "the line inside the note stops at its row");
    }

    /// The first row, under the step numbers, and the last, over the grid's foot, are as tall as the rows between them.
    #[test]
    fn every_pitch_row_is_as_tall_as_any_other() {
        let pitches = [2, 1, 0, -1];
        let rows = pitches.map(|pitch| row_of(pitch, empty_cells()));
        let drawing = shapes_of(&roll_of_rows(rows.into()));
        let roles = [Role::GridFrame, Role::PitchLine, Role::OctaveBoundary];
        let lines = roles.iter().flat_map(|role| drawing.lines_of(*role));
        let across = lines.filter(|(from, to)| from.y == to.y).map(|(from, _)| from.y);
        let over_rows = lines_around_row().0;
        let edges: BTreeSet<u32> = across.filter(|down| *down >= over_rows).collect();
        let expected = (0..=pitches.len() as u32).map(|row| over_rows + row * DOTS_DOWN);
        assert_eq!(edges, expected.collect(), "a line at the edge of each row");
        let frames = drawing.boxes_of(Role::Cursor);
        assert_eq!(frames.len(), pitches.len());
        assert!(frames.iter().all(|frame| frame.height == DOTS_DOWN), "{frames:?}");
    }

    #[test]
    fn an_octaves_boundary_stands_under_its_lowest_row_and_never_under_the_last_row() {
        let rows =
            |pitches: &[i64]| pitches.iter().map(|pitch| row_of(*pitch, empty_cells())).collect();
        let octave_start = 0;
        let drawing =
            shapes_of(&roll_of_rows(rows(&[octave_start + 1, octave_start, octave_start - 1])));
        let start_row = 1;
        let under_start = (PITCH_LINE + start_row + 1) as u32 * DOTS_DOWN;
        let boundaries = drawing.lines_of(Role::OctaveBoundary);
        let heights: Vec<(u32, u32)> = boundaries.iter().map(|(from, to)| (from.y, to.y)).collect();
        assert_eq!(
            heights,
            vec![(under_start, under_start)],
            "one boundary, under the octave's start"
        );
        let under_first = (PITCH_LINE + 1) as u32 * DOTS_DOWN;
        let pitch_lines: Vec<u32> =
            drawing.lines_of(Role::PitchLine).iter().map(|(from, _)| from.y).collect();
        assert_eq!(pitch_lines, vec![under_first], "a line under every other row but the last");
        let drawing = shapes_of(&roll_of_rows(rows(&[octave_start + 1, octave_start])));
        assert_eq!(drawing.lines_of(Role::OctaveBoundary), Vec::new(), "none under the last row");
    }

    /// The dots down the lines over and under the grid's first pitch row are at.
    fn lines_around_row() -> (u32, u32) {
        (PITCH_LINE as u32 * DOTS_DOWN, (PITCH_LINE as u32 + 1) * DOTS_DOWN)
    }

    /// Empty cells, the cursor on its step.
    fn empty_cells() -> Vec<RollCell> {
        (FIRST..LAST).map(|step| RollCell::of(CellKind::Empty, step == CURSOR_STEP)).collect()
    }

    /// A note of a kind starting on the cursor's step and lasting into the next a part of its cell's dots, the cursor
    /// on its start.
    fn cells_with_note(kind: CellKind, last_dots: u32) -> Vec<RollCell> {
        let mut cells = empty_cells();
        let note = RollCell {
            kind,
            mark: None,
            note: Some(CoveringNote {
                start: CURSOR_STEP,
                settings: PLAIN_SETTINGS,
                is_tied: false,
            }),
            dots: CELL_DOTS,
            selected: true,
        };
        cells[CURSOR_STEP] = note.clone();
        cells[CURSOR_STEP + 1] = RollCell { dots: last_dots, selected: false, ..note };
        cells
    }

    fn shapes_of(grid: &RollGrid) -> Drawing {
        let mut drawing = Drawing::from_lines(&grid.draw(&mut Map::default()));
        grid.add_shapes(&mut drawing, 0);
        drawing
    }

    fn dot_of(grid: &RollGrid, step: usize) -> u32 {
        grid.columns().cell_dot(step).expect("the step on screen")
    }

    /// The dot across of the line at a step's left.
    fn line_of(grid: &RollGrid, step: usize) -> u32 {
        grid.columns().line_dot(step).expect("the step on screen")
    }

    /// A note lasting a step and a quarter is one box filling its steps, from just inside the line at its first
    /// step's left to just inside a quarter of the way into its second, across the line between them, and its row's
    /// height less a dot above and below.
    #[test]
    fn a_note_is_one_box_filling_its_steps_as_long_as_it_sounds() {
        let quarter = CELL_DOTS / QUARTERS;
        let grid = roll_of(cells_with_note(CellKind::Note, quarter));
        let notes = shapes_of(&grid).boxes_of(Role::Note);
        assert_eq!(notes.len(), 1, "{notes:?}");
        let note = notes[0];
        let step_dots = grid.columns().step_dots();
        assert_eq!(note.left, line_of(&grid, CURSOR_STEP) + NOTE_INSET_DOTS);
        let end = line_of(&grid, CURSOR_STEP + 1) + step_dots / QUARTERS;
        assert_eq!(note.left + note.width, end - NOTE_INSET_DOTS);
        let row_top = PITCH_LINE as u32 * DOTS_DOWN;
        assert_eq!(
            (note.top, note.height),
            (row_top + NOTE_INSET_DOTS, DOTS_DOWN - 2 * NOTE_INSET_DOTS)
        );
    }

    /// Every note has one drag handle: its area a quarter step either side of the note's right edge, down its row.
    #[test]
    fn a_notes_drag_handle_reaches_a_quarter_step_either_side_of_its_right_edge() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let handles: Vec<DotArea> = shapes_of(&grid)
            .primitives
            .into_iter()
            .filter_map(|primitive| match primitive {
                Primitive::Handle { area } => Some(area),
                _ => None,
            })
            .collect();
        assert_eq!(handles.len(), 1);
        let area = handles[0];
        let (edge, reach) = (line_of(&grid, AFTER_NOTE), grid.drag_reach().dots);
        assert_eq!(reach, grid.columns().step_dots() / QUARTERS);
        assert_eq!((area.left, area.left + area.width), (edge - reach, edge + reach));
        assert_eq!(area.height, DOTS_DOWN, "the area down the note's row");
    }

    /// A grid is as wide with a note at the end of its last step on screen as without one.
    #[test]
    fn a_note_on_the_last_step_leaves_the_grid_as_wide_as_it_is() {
        let mut grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        grid.last = AFTER_NOTE;
        for part in &mut grid.parts {
            if let RollPart::Pitch(row) = part {
                row.steps.retain(|(step, ..)| *step < AFTER_NOTE);
            }
        }
        let drawing = shapes_of(&grid);
        assert!(drawing.primitives.iter().any(|shape| shape.role() == Role::DragHandle));
        let widest = drawing.lines.iter().map(|line| line.chars().count()).max();
        assert_eq!(widest, Some(grid.columns().right_column() + 1), "{:#?}", drawing.lines);
    }

    /// The pointer inside a note's drag area is on its last cell's right edge, either side of the edge; just outside
    /// it, on the body of the cell there.
    #[test]
    fn a_point_inside_a_notes_drag_area_is_its_right_edge_and_outside_it_a_cells_body() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let (edge, reach) = (line_of(&grid, AFTER_NOTE), grid.drag_reach().dots);
        let last = AFTER_NOTE - 1;
        let spot = |x: u32| grid.cell_at(PITCH_LINE, x).map(|spot| (spot.step, spot.grip));
        assert_eq!(spot(edge + reach - 1), Some((last, RollGrip::RightEdge)), "just past the edge");
        assert_eq!(spot(edge - reach), Some((last, RollGrip::RightEdge)), "just before the edge");
        assert_eq!(spot(edge + reach), Some((last + 1, RollGrip::Body)), "past the area");
        assert_eq!(spot(edge - reach - 1), Some((last, RollGrip::Body)), "before the area");
    }

    #[test]
    fn a_chords_other_note_and_a_note_whose_root_is_moved_each_draw_in_their_role() {
        for (kind, role) in
            [(CellKind::Ghost, Role::ChordNote), (CellKind::Hollow, Role::HollowNote)]
        {
            let drawing = shapes_of(&roll_of(cells_with_note(kind, CELL_DOTS)));
            assert_eq!(drawing.boxes_of(role).len(), 1, "{kind:?}");
            assert!(drawing.boxes_of(Role::Note).is_empty(), "{kind:?}");
        }
    }

    /// A grab's or an accidental's mark on a note stands on the note's box in the role of text on a note.
    #[test]
    fn a_mark_on_a_note_is_text_on_the_note() {
        let mut cells = cells_with_note(CellKind::Note, CELL_DOTS);
        cells[CURSOR_STEP].mark = Some(marks::MSG_GRAB_NOTE_MARK.to_string());
        let mark_column = cells[CURSOR_STEP].mark_column();
        let grid = roll_of(cells);
        let drawing = shapes_of(&grid);
        let cell_column = grid.cell_column(CURSOR_STEP).expect("the step on screen");
        let column = (cell_column + mark_column) as u32;
        let on_note: Vec<&RoleRun> = drawing.runs_of(Role::OnNote).collect();
        assert_eq!(on_note.len(), 1);
        assert_eq!((on_note[0].line, on_note[0].column), (PITCH_LINE as u32, column));
    }

    /// The cursor on a note is a frame around its own cell, however long the note, over the glass left clear a dot wide
    /// just inside it.
    #[test]
    fn the_cursor_on_a_long_note_frames_its_own_cell_with_a_dot_of_glass_inside() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let drawing = shapes_of(&grid);
        let cursor = drawing.boxes_of(Role::Cursor);
        let note = drawing.boxes_of(Role::Note);
        assert_eq!((cursor.len(), note.len()), (1, 1));
        let (cursor, note) = (cursor[0], note[0]);
        assert_eq!(cursor.left, line_of(&grid, CURSOR_STEP));
        assert_eq!(cursor.width, grid.columns().step_dots(), "a step wide");
        assert!(note.left + note.width > cursor.left + cursor.width, "the note goes on past it");
        assert_eq!((cursor.top, cursor.top + cursor.height), lines_around_row());
        let gap = drawing.boxes_of(Role::CursorGap);
        let inside = |area: &DotArea| {
            area.left >= cursor.left
                && area.left + area.width <= cursor.left + cursor.width
                && area.top >= cursor.top
                && area.top + area.height <= cursor.top + cursor.height
        };
        assert!(gap.iter().all(|area| inside(area) && area.width.min(area.height) == 1));
        let dots: u32 = gap.iter().map(|area| area.width * area.height).sum();
        assert_eq!(dots, 2 * (cursor.width + cursor.height) - gap.len() as u32, "once around it");
    }

    #[test]
    fn the_cursor_outlines_an_empty_cell_from_line_to_line() {
        let grid = roll_of(empty_cells());
        let drawing = shapes_of(&grid);
        let cursor = drawing.boxes_of(Role::Cursor);
        assert_eq!(cursor.len(), 1);
        let left = line_of(&grid, CURSOR_STEP);
        assert_eq!((cursor[0].left, cursor[0].width), (left, grid.columns().step_dots()));
        assert_eq!((cursor[0].top, cursor[0].top + cursor[0].height), lines_around_row());
        assert!(drawing.primitives.iter().all(|shape| shape.role() != Role::DragHandle));
    }

    /// The play head can stand across every step on screen, down the pitch rows, at a part of a dot between two dots,
    /// so that it moves smoothly (the user, 2026-12-17).
    #[test]
    fn the_play_head_spans_the_pitch_rows_and_stands_between_dots() {
        let grid = roll_of(empty_cells());
        let step = 2;
        let drawing = shapes_of(&grid);
        let span = drawing.play_head.expect("where the play head can stand");
        assert_eq!((span.first_step, span.last_step), (FIRST as u32, LAST as u32));
        let row_top = PITCH_LINE as u32 * DOTS_DOWN;
        assert_eq!((span.top, span.bottom), (row_top, row_top + DOTS_DOWN));
        let left = dot_of(&grid, step);
        let start = span.dot(step as u32, 0.0).expect("the step on screen");
        assert!(start < f64::from(left));
        let step_width = f64::from(span.width) / f64::from(span.last_step - span.first_step);
        assert_eq!(start + step_width, f64::from(left + CELL_DOTS));
        let quarter = 0.25;
        let between = span.dot(step as u32, quarter).expect("the step on screen");
        assert_eq!(between, start + quarter * step_width);
        assert_eq!(span.dot(LAST as u32, 0.0), None, "a step off screen");
    }

    #[test]
    fn the_roll_reports_the_cursors_cell() {
        let grid = roll_of(empty_cells());
        let mut map = Map::default();
        grid.draw(&mut map);
        let cell = map.cursor().expect("the cursor's cell is reported");
        assert_eq!(cell.top, PITCH_LINE);
        assert_eq!(Some(cell.left), grid.cell_column(CURSOR_STEP));
    }
}
