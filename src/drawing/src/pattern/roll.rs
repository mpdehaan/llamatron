// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's piano roll: the line of its steps on screen, the whole pattern small, a row a pitch with a cell a
//! step, the rules between octaves, the line describing the cursor's step under it, and under that the box open there;
//! lays it out so that the cursor is on screen, and finds the cell under a character.

use std::ops::Range;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::HALVES;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::rows::DEFAULT_RATCHET;
use llamatron_model::objects::pattern::step_description::step_description;
use llamatron_model::objects::song::DEFAULT_VELOCITY;
use llamatron_model::pages::pattern_rows::box_lines::BoxLine;
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_strings::marks;

use crate::drawn::{Drawing, LineKind};
use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::chord_row::ChordRow;
use crate::pattern::header::{places_line, settings_shown_text, steps_shown_text};
use crate::pattern::overview::{Overview, OVERVIEW_LINES};
use crate::pattern::scroll::{scroll_top_pitch, visible_pitches, PitchSpan, RollTop};
use crate::pattern::step_box::{BoxCursor, StepBox, FRAME_LINES};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{
    CellEdge, CellKind, CoveringNote, LabelKind, PatternGridWidths, RollCell, RollRow, StepColumns,
    StepSpan, CELL_DOTS,
};
use crate::roll_grid::{RollGlide, RollGrid, RollPart, RollSpot};
use crate::text::Text;
use crate::viewport::ScrollingList;
use crate::{fit, Styles, SPACE};

/// The lines of the piano roll's body besides its pitch rows and its overview: the line of the steps on screen, the
/// frame's top, the bars and chords, the step numbers, and the line describing the cursor's step under a blank one.
const LINES_AROUND_ROWS: usize = 6;
/// The fewest pitch rows a box under the roll leaves it: the cursor's with one over it and one under it.
const LEAST_PITCH_ROWS: usize = 3;
/// The line the overview starts on, under the line of the steps on screen.
const OVERVIEW_TOP: usize = 1;
/// The lines under a grid that describe the cursor's step: a blank one, where there is room, and the line itself.
pub(crate) const LINES_AFTER_GRID: usize = 2;

/// The narrowest note, in dots across its first cell, that a mark in its middle has room on beside the signs at its
/// corners.
const LEAST_MARKED_DOTS: u32 = 14;

/// A cell of the roll: its pitch and step, the cursor's step where the cursor is on its row, and the velocity of a note
/// with none of its own.
#[derive(Clone, Copy)]
struct RollStep {
    pitch: i64,
    step: usize,
    cursor_step: Option<usize>,
    default_velocity: i64,
}

/// The steps on screen, from the first to before the last, the steps that start a beat, the cursor's pitch, and the
/// velocity of a note with none of its own.
struct VisibleSteps {
    first: usize,
    last: usize,
    beats: BeatSteps,
    cursor_pitch: i64,
    default_velocity: i64,
}

/// The lines of the box open under the roll, and which of them are on screen.
struct BoxRows {
    lines: Vec<BoxLine>,
    shown: ScrollingList,
}

impl BoxRows {
    /// How many lines the box is drawn on.
    fn height(&self) -> usize {
        FRAME_LINES + self.shown.visible_items().len()
    }
}

/// The piano roll as it is drawn in a room: the line of the steps on screen, the whole pattern small, where there is room
/// for it, the grid under them, the lines from the grid to the box under it, and the box, where one is open.
struct RollDrawn {
    places: Text,
    overview: Option<Overview>,
    grid: RollGrid,
    lines_after_grid: usize,
    step_box: Option<StepBox>,
}

impl RollDrawn {
    /// The lines over the grid.
    fn lines_above(&self) -> Vec<Text> {
        let overview = self.overview.as_ref().map(Overview::lines).unwrap_or_default();
        std::iter::once(self.places.clone()).chain(overview).collect()
    }

    /// How many lines are over the grid.
    fn height_above(&self) -> usize {
        OVERVIEW_TOP + self.overview.as_ref().map_or(0, |_| OVERVIEW_LINES)
    }

    /// The line the box under the roll starts on.
    fn box_top(&self) -> usize {
        self.height_above() + self.grid.parts.len() + self.lines_after_grid
    }
}

/// Whether a body of a height has room for the overview over at least an octave of a roll's rows.
fn has_overview(roll: &Roll<'_>, height: usize) -> bool {
    height >= LINES_AROUND_ROWS + OVERVIEW_LINES + roll.rows_an_octave()
}

/// The dots across a part of a step fills, rounded to the nearest dot, but never to none or to the whole cell.
fn filled_dots(part: Rational) -> u32 {
    let twice = HALVES as i128;
    let dots = (part.numerator() * i128::from(CELL_DOTS) * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (dots as u32).clamp(1, CELL_DOTS - 1)
}

/// The lines under a grid that describe the cursor's step across a width: the last of a number of them, the others blank.
pub(crate) fn description_lines(said: &str, line_count: usize, width: usize) -> Vec<Text> {
    let fitted = fit(said, width.saturating_sub(1));
    let mut lines = vec![Text::default(); line_count.saturating_sub(1)];
    lines.push(Text::styled(&format!("{SPACE}{fitted}"), Styles::BOLD));
    lines
}

impl<'a> PatternDrawing<'a> {
    /// The settings of the box open under the roll in a body of a height: as many as leave the roll its fewest pitch rows,
    /// scrolled only as far as shows the cursor's; none where no box is open.
    fn box_rows(&self, rows: &PatternRows<'_>, height: usize) -> Option<BoxRows> {
        let lines = rows.box_lines(self.open_box?);
        let room = height.saturating_sub(LINES_AROUND_ROWS + LEAST_PITCH_ROWS + FRAME_LINES).max(1);
        let shown = ScrollingList {
            item_count: lines.len(),
            visible_count: room,
            previous_first: self.scroll.first_box_row,
            cursor: self.cursor.row.min(lines.len().saturating_sub(1)),
        };
        Some(BoxRows { lines, shown })
    }

    /// The part of a body of a size that the roll is laid out in, over the box open under it.
    fn roll_room(&self, rows: &PatternRows<'_>, body: Size) -> Size {
        let box_height = self.box_rows(rows, body.height).map_or(0, |box_rows| box_rows.height());
        Size { height: body.height.saturating_sub(box_height), ..body }
    }

    /// Where the roll's highest row on screen is, and its pitch rows in a body of a height with the row that stays in
    /// sight: the cursor's, or the highest on screen where a person moved the view there; a drum's roll opening on the
    /// octave the drum is played in.
    fn pitch_span<'r>(
        &self,
        roll: &Roll<'_>,
        (rows, pitch): (&'r [i64], i64),
        height: usize,
    ) -> (RollTop, PitchSpan<'r>) {
        let overview = if has_overview(roll, height) { OVERVIEW_LINES } else { 0 };
        let room = height.saturating_sub(LINES_AROUND_ROWS + overview).max(1);
        let opening = roll.drum_octave().map(|octave| octave.start);
        match self.moved.top_pitch {
            Some(top) => (RollTop::Pitch(top), PitchSpan { rows, pitch: top, room, opening }),
            None => (self.scroll.roll_top, PitchSpan { rows, pitch, room, opening }),
        }
    }

    /// The drawing with its cursor's step held to the pattern, its pitch placed, and scrolled to show both in a body of
    /// a size.
    pub fn roll_laid_out(&self, body: Size) -> PatternDrawing<'a> {
        self.laid_out_on(&self.roll(), body)
    }

    /// The drawing laid out on its pattern's roll in a body of a size.
    fn laid_out_on(&self, roll: &Roll<'_>, body: Size) -> PatternDrawing<'a> {
        let count = roll.pattern.step_count() as usize;
        let mut laid = *self;
        laid.cursor.step = self.cursor_step(count);
        let settings = self.rows();
        let widths = PatternGridWidths::with_label(laid.label_width(&settings, roll));
        laid.scroll.first_step = laid.shown_steps(count, widths.steps_across(body.width)).0;
        let box_rows = self.box_rows(&settings, body.height);
        laid.scroll.first_box_row =
            box_rows.map_or(0, |box_rows| box_rows.shown.visible_items().start);
        let rows = roll.rows(self.fixed_rows);
        let pitch = roll.cursor_pitch(laid.cursor.pitch, &rows);
        laid.cursor.pitch = Some(pitch);
        let room = self.roll_room(&settings, body);
        let (top, span) = self.pitch_span(roll, (&rows, pitch), room.height);
        laid.scroll.roll_top = RollTop::Pitch(scroll_top_pitch(top, &span));
        laid
    }

    /// The highest pitch on screen once the roll, as it is scrolled in a body of a size, scrolls only as far as shows
    /// the row of a pitch.
    pub fn top_pitch_showing(&self, pitch: i64, body: Size) -> i64 {
        let roll = self.roll();
        let rows = roll.rows(self.fixed_rows);
        let cursor = roll.cursor_pitch(self.cursor.pitch, &rows);
        let room = self.roll_room(&self.rows(), body);
        let (top, shown) = self.pitch_span(&roll, (&rows, cursor), room.height);
        let top = RollTop::Pitch(scroll_top_pitch(top, &shown));
        scroll_top_pitch(top, &PitchSpan { pitch, ..shown })
    }

    /// The piano roll laid out in a body of a size, with the line describing the cursor's step and the box open under it,
    /// its lines rows that notes are on as bars.
    pub fn roll_body(&self, body: Size) -> PageImage {
        let roll = self.roll();
        self.laid_out_on(&roll, body).body_on(&roll, body)
    }

    /// The body drawn from its pattern's roll, as it is laid out.
    fn body_on(&self, roll: &Roll<'_>, body: Size) -> PageImage {
        let drawn = self.roll_drawn(roll, body);
        let mut lines = drawn.lines_above();
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(drawn.grid.draw(&mut map));
        let said = step_description(roll, self.scope.song(), self.cursor.step);
        lines.extend(description_lines(&said, drawn.lines_after_grid, body.width));
        let box_top = drawn.box_top();
        let mut box_map = Map::default();
        lines.extend(drawn.step_box.iter().flat_map(|step_box| step_box.draw(&mut box_map)));
        let mut drawing = Drawing::from_lines(&lines);
        drawing.line_kind = LineKind::NoteRow;
        if let Some(overview) = &drawn.overview {
            overview.add_shapes(&mut drawing, OVERVIEW_TOP);
        }
        drawn.grid.add_shapes(&mut drawing, above);
        if let Some(step_box) = &drawn.step_box {
            step_box.add_shapes(&mut drawing, box_top);
        }
        let map = if self.is_in_box { box_map.below(box_top) } else { map.below(above) };
        PageImage { drawing, map }
    }

    /// The cells of the piano roll a window draws in the room it has, the roll drawn once: the cell at a line and a dot
    /// across of its drawing; none where no cell is drawn there, such as on a label.
    pub fn roll_spots(&self, body: Size) -> impl Fn(usize, u32) -> Option<RollSpot> {
        let drawn = self.roll_drawn(&self.roll(), body);
        move |line, x| drawn.grid.cell_at(line.checked_sub(drawn.height_above())?, x)
    }

    /// The cell of the box open under the roll at a line and a column of the roll's drawing: its setting, by its place among
    /// the box's, and its step; none where no cell of the box is there.
    pub fn box_cell(&self, body: Size, (line, column): (usize, usize)) -> Option<(usize, usize)> {
        let drawn = self.roll_drawn(&self.roll(), body);
        drawn.step_box.as_ref()?.cell_at(line.checked_sub(drawn.box_top())?, column)
    }

    /// The step of the whole pattern drawn small at a line and a dot across of the roll's drawing; none off it.
    pub fn overview_step(&self, body: Size, line: usize, x: u32) -> Option<usize> {
        let overview = self.roll_drawn(&self.roll(), body).overview?;
        let is_on_line = (OVERVIEW_TOP..OVERVIEW_TOP + OVERVIEW_LINES).contains(&line);
        overview.step_at(x).filter(|_| is_on_line)
    }

    /// The step of the whole pattern drawn small a drag on it is over at a dot across, on whatever line, its first or
    /// last step past either end; none where it is not drawn.
    pub fn overview_step_toward(&self, body: Size, x: u32) -> Option<usize> {
        Some(self.roll_drawn(&self.roll(), body).overview?.step_toward(x))
    }

    /// The steps the roll shows, from the first to before the last.
    pub fn roll_steps(&self, body: Size) -> Range<usize> {
        let roll = self.roll();
        let widths = PatternGridWidths::with_label(self.label_width(&self.rows(), &roll));
        let shown = widths.steps_across(body.width);
        let (first, last) = self.shown_steps(roll.pattern.step_count() as usize, shown);
        first..last
    }

    /// The cell of the piano roll a drag of a note stands on at a line and a dot across of its drawing, in the room the
    /// window has: the cell drawn there, else past the steps drawn the step next beyond them; none past the pattern's
    /// steps.
    pub fn roll_drag_spot(&self, body: Size, line: usize, x: u32) -> Option<RollSpot> {
        let roll = self.roll();
        let drawn = self.roll_drawn(&roll, body);
        let spot = drawn.grid.drag_cell_at(line.checked_sub(drawn.height_above())?, x)?;
        (spot.step < roll.pattern.step_count() as usize).then_some(spot)
    }

    fn pitch_row(&self, roll: &Roll<'_>, pitch: i64, window: &VisibleSteps) -> RollPart {
        let (first, last, beats) = (window.first, window.last, &window.beats);
        let on_row = pitch == window.cursor_pitch && !self.is_in_box;
        let step = self.cursor.step;
        let label_kind =
            if on_row || roll.is_degree(pitch) { LabelKind::Plain } else { LabelKind::Dim };
        let cursor_step = on_row.then_some(step);
        let steps = (first..last)
            .map(|each| {
                let default_velocity = window.default_velocity;
                let at = RollStep { pitch, step: each, cursor_step, default_velocity };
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
            chord_steps: roll.chord_steps(pitch),
            compared: roll.compared_on(pitch),
        })
    }

    /// The box open under the roll in a body of a height, its steps those of the roll's grid; none where none is open.
    fn step_box(&self, rows: &PatternRows<'_>, grid: &RollGrid, height: usize) -> Option<StepBox> {
        let BoxRows { lines, shown } = self.box_rows(rows, height)?;
        let steps = StepSpan { first: grid.first, last: grid.last, beats: &grid.beats };
        let widths = PatternGridWidths::with_label(grid.label_width);
        let row = self.is_in_box.then_some(shown.cursor);
        let cursor = BoxCursor { step: self.cursor.step, row };
        Some(StepBox::new(rows, (&lines, shown), (steps, widths), cursor))
    }

    /// The piano roll and the box under it in the room a window has, drawn from its pattern's roll.
    fn roll_drawn(&self, roll: &Roll<'_>, body: Size) -> RollDrawn {
        let settings = self.rows();
        let Size { width, height } = self.roll_room(&settings, body);
        let rows = roll.rows(self.fixed_rows);
        let pitch = roll.cursor_pitch(self.cursor.pitch, &rows);
        let label_width = self.label_width(&settings, roll);
        let count = roll.pattern.step_count() as usize;
        let shown = PatternGridWidths::with_label(label_width).steps_across(width);
        let (first, last) = self.shown_steps(count, shown);
        let (top, span) = self.pitch_span(roll, (&rows, pitch), height);
        let pitches = visible_pitches(top, &span);
        let first_row = rows.iter().position(|row| pitches.first() == Some(row)).unwrap_or(0);
        let beats = BeatSteps::of(roll.pattern, self.scope);
        let box_rows = self.box_rows(&settings, body.height);
        let settings_shown =
            box_rows.map_or_else(String::new, |rows| settings_shown_text(&rows.shown));
        let places = places_line(&[steps_shown_text(count, first, last), settings_shown], width);
        let span = StepSpan { first, last, beats: &beats };
        let widths = PatternGridWidths::with_label(label_width);
        let columns = (label_width, StepColumns { span, widths }.right_column());
        let overview =
            has_overview(roll, height).then(|| Overview::new(roll, &beats, first..last, columns));
        let window = VisibleSteps {
            first,
            last,
            beats: beats.clone(),
            cursor_pitch: pitch,
            default_velocity: self.scope.song().get(&DEFAULT_VELOCITY),
        };
        let mut parts =
            vec![RollPart::Top, RollPart::Chords(ChordRow::new(roll, span)), RollPart::StepNumbers];
        parts.extend(pitches.iter().map(|each| self.pitch_row(roll, *each, &window)));
        let glides = roll.glides().into_iter().map(|[from, to]| RollGlide { from, to }).collect();
        let row_count = rows.len();
        let grid =
            RollGrid { parts, first, last, first_row, row_count, beats, glides, label_width };
        let step_box = self.step_box(&settings, &grid, body.height);
        let mut drawn = RollDrawn { places, overview, grid, lines_after_grid: 1, step_box };
        if drawn.height_above() + drawn.grid.parts.len() + LINES_AFTER_GRID <= height {
            drawn.lines_after_grid = LINES_AFTER_GRID;
        }
        drawn
    }
}

/// How many dots across a note's cell on a step fills: its last cell only as much of a step as the note lasts there.
fn note_dots(note: &RollNote, step: usize) -> u32 {
    if step == note.last_step() {
        note.part_of_last_step().map_or(CELL_DOTS, filled_dots)
    } else {
        CELL_DOTS
    }
}

/// The mark in a note's first cell: a grab's, else its accidental where the rows are degrees alone.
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
    let RollStep { pitch, step, cursor_step, .. } = *at;
    let Some(note) = roll.note_on(pitch, step) else {
        let selected = cursor_step == Some(step);
        return (CellEdge::Divider, RollCell::of(CellKind::Empty, selected));
    };
    let is_inside = note.first_step() < step && step > first;
    (if is_inside { CellEdge::Covered } else { CellEdge::Divider }, covered_cell(roll, at, note))
}

/// A cell a note covers, drawn as its step's own note or as one of its chord's other notes.
fn covered_cell(roll: &Roll<'_>, at: &RollStep, note: &RollNote) -> RollCell {
    let RollStep { pitch, step, cursor_step, default_velocity } = *at;
    let start = note.first_step();
    let settings = NoteSettings::from_step(roll, start, default_velocity);
    let covering =
        CoveringNote { start, settings, repeats_in_first_step: roll.is_long_by_ties(start) };
    let dots = note_dots(note, step);
    let kind = if roll.pitch_of(start) != Some(pitch) {
        CellKind::Ghost
    } else if roll.is_root_moved_or_omitted(start) {
        CellKind::Hollow
    } else {
        CellKind::Note
    };
    let has_room = settings.ratchet == DEFAULT_RATCHET && dots >= LEAST_MARKED_DOTS;
    let is_marked = start == step && kind != CellKind::Ghost && has_room;
    let mark = if is_marked { note_mark(roll, start) } else { None };
    let selected = cursor_step == Some(step);
    RollCell { kind, mark, note: Some(covering), dots, selected }
}
