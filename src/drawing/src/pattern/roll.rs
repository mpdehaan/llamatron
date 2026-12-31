// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern: the line of its steps on screen, the whole pattern small, a row a pitch or a drum with a cell a step,
//! the line describing the cursor's step under them, and under that the box of settings; lays it out so that the cursor
//! is on screen, and finds the cell under a character.

use std::ops::Range;

use llamatron_model::objects::pattern::beat_steps::BeatSteps;

use crate::drawn::{Drawing, LineKind};
use crate::geometry::Size;
use crate::map::{Map, PageImage};
use crate::pattern::chord_row::ChordRow;
use crate::pattern::header::{places_line, settings_shown_text, steps_shown_text};
use crate::pattern::note_cells::row_cells;
use crate::pattern::overview::Overview;
use crate::pattern::parts::PatternParts;
use crate::pattern::room::{CellSize, PatternRoom, ROLL_CELLS};
use crate::pattern::rows_map::MappedRows;
use crate::pattern::scroll::{RowSpan, TopRow};
use crate::pattern::step_box::{BoxCursor, StepBox, FRAME_LINES};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{LabelKind, PatternGridWidths, RollRow, StepColumns, StepSpan};
use crate::roll_grid::{RollGrid, RollPart, RollSpot};
use crate::text::Text;
use crate::viewport::ScrollingList;
use crate::{fit, Styles, SPACE};

/// The lines of a pattern's drawing besides its rows, its overview and its box: the line of the steps on screen, the
/// frame's top, the bars and chords, the step numbers, and the line describing the cursor's step.
const LINES_AROUND_ROWS: usize = 5;
/// The blank line under a grid, over the line describing the cursor's step.
const BLANK_LINES: usize = 1;
/// The fewest rows the box under the grid leaves it: the cursor's with one over it and one under it.
const LEAST_ROWS: usize = 3;
/// The line the overview starts on, under the line of the steps on screen.
const OVERVIEW_TOP: usize = 1;

/// What a pattern draws, at the size it is drawn at in a room: the numbers of its rows from the highest, how wide its
/// labels and cells are, and the characters across and the lines down that the size leaves it.
struct SizedParts<'a> {
    parts: PatternParts<'a>,
    rows: Vec<i64>,
    widths: PatternGridWidths,
    line_kind: LineKind,
    body: Size,
}

impl<'a> SizedParts<'a> {
    /// The parts at the largest of their sizes at which every row is on screen, else at the smallest.
    fn new(parts: PatternParts<'a>, room: PatternRoom) -> SizedParts<'a> {
        let rows = parts.rows.rows();
        let box_height = parts.box_rows.as_ref().map_or(0, |rows| FRAME_LINES + rows.count());
        let whole = rows.len() + LINES_AROUND_ROWS + box_height;
        let sizes = parts.rows.cell_sizes();
        let fits_whole = |size: &&CellSize| whole <= room.height(size.line_kind);
        let CellSize { width, line_kind } =
            sizes.iter().find(fits_whole).or(sizes.last()).copied().unwrap_or(ROLL_CELLS);
        SizedParts {
            widths: PatternGridWidths { label: parts.label_width, cell: width },
            body: Size { width: room.width, height: room.height(line_kind) },
            parts,
            rows,
            line_kind,
        }
    }

    fn step_count(&self) -> usize {
        self.parts.rows.pattern().step_count() as usize
    }

    /// How many rows a height has room for under an overview of some lines, with a blank line under them unless every row
    /// is on screen only without it.
    fn row_room(&self, height: usize, overview_lines: usize) -> usize {
        let room = height.saturating_sub(LINES_AROUND_ROWS + overview_lines);
        if room == self.rows.len() {
            room
        } else {
            room.saturating_sub(BLANK_LINES)
        }
    }

    /// The lines of the overview in a height: none where it has no room for the fewest rows there are to be under it.
    fn overview_lines(&self, height: usize) -> usize {
        let line_count = self.parts.rows.overview_lines();
        if self.row_room(height, line_count) >= self.parts.rows.rows_under_overview() {
            line_count
        } else {
            0
        }
    }
}

/// The steps on screen with the row of the cursor.
struct GridView<'a> {
    columns: StepColumns<'a>,
    cursor_row: i64,
}

/// A pattern as it is drawn in a room: the line of the steps on screen, the whole pattern small, where there is room for
/// it, the grid under them, all of its rows, the lines from the grid to the box under it, and the box, where one is
/// open.
struct DrawnPattern {
    places: Text,
    overview: Option<Overview>,
    grid: RollGrid,
    rows: MappedRows,
    lines_after_grid: usize,
    step_box: Option<StepBox>,
}

impl DrawnPattern {
    /// The lines over the grid.
    fn lines_above(&self) -> Vec<Text> {
        let overview = self.overview.as_ref().map(Overview::lines).unwrap_or_default();
        std::iter::once(self.places.clone()).chain(overview).collect()
    }

    /// How many lines are over the grid.
    fn height_above(&self) -> usize {
        OVERVIEW_TOP + self.overview.as_ref().map_or(0, Overview::line_count)
    }

    /// The line the box under the grid starts on.
    fn box_top(&self) -> usize {
        self.height_above() + self.grid.parts.len() + self.lines_after_grid
    }
}

/// The lines under a grid that describe the cursor's step across a width: the last of a number of them, the others blank.
fn description_lines(said: &str, line_count: usize, width: usize) -> Vec<Text> {
    let fitted = fit(said, width.saturating_sub(1));
    let mut lines = vec![Text::default(); line_count.saturating_sub(1)];
    lines.push(Text::styled(&format!("{SPACE}{fitted}"), Styles::BOLD));
    lines
}

impl<'a> PatternDrawing<'a> {
    fn sized_parts(&self, room: PatternRoom) -> SizedParts<'a> {
        SizedParts::new(self.parts(), room)
    }

    /// The rows on screen of the box under the grid: as many as leave the grid its fewest rows, scrolled only as far as
    /// shows the cursor's; none where no box is open.
    fn shown_box_rows(&self, sized: &SizedParts<'_>) -> Option<ScrollingList> {
        let rows = sized.parts.box_rows.as_ref()?;
        let taken = LINES_AROUND_ROWS + BLANK_LINES + LEAST_ROWS + FRAME_LINES;
        Some(ScrollingList {
            item_count: rows.count(),
            visible_count: sized.body.height.saturating_sub(taken).max(1),
            previous_first: self.scroll.first_box_row,
            cursor: rows.cursor_row(&self.cursor).min(rows.count().saturating_sub(1)),
        })
    }

    /// The lines of a body over the box under its grid.
    fn height_over_box(&self, sized: &SizedParts<'_>) -> usize {
        let shown = self.shown_box_rows(sized).map(|shown| shown.visible_items().len());
        sized.body.height.saturating_sub(shown.map_or(0, |rows| FRAME_LINES + rows))
    }

    /// Where the highest row on screen is, and the rows with the one that stays in sight: the cursor's, or the highest on
    /// screen where a person moved the view there.
    fn row_span<'r>(&self, sized: &'r SizedParts<'_>) -> (TopRow, RowSpan<'r>) {
        let height = self.height_over_box(sized);
        let span = RowSpan {
            rows: &sized.rows,
            cursor: sized.parts.rows.cursor_row(&self.cursor, &sized.rows),
            room: sized.row_room(height, sized.overview_lines(height)).max(1),
            opening: sized.parts.rows.opening_row(),
        };
        match self.moved.top_row {
            Some(top) => (TopRow::At(top), RowSpan { cursor: top, ..span }),
            None => (self.scroll.top, span),
        }
    }

    /// The drawing with its cursor put on a step and a row that the pattern has, and scrolled to show both in a room.
    pub fn laid_out(&self, room: PatternRoom) -> PatternDrawing<'a> {
        self.laid_out_on(&self.sized_parts(room))
    }

    fn laid_out_on(&self, sized: &SizedParts<'_>) -> PatternDrawing<'a> {
        let count = sized.step_count();
        let mut laid = *self;
        laid.cursor.step = self.cursor.step.min(count.saturating_sub(1));
        laid.cursor = sized.parts.rows.placed_cursor(laid.cursor, &sized.rows);
        laid.scroll.first_step =
            laid.shown_steps(count, sized.widths.steps_across(sized.body.width)).0;
        laid.scroll.first_box_row =
            self.shown_box_rows(sized).map_or(0, |shown| shown.visible_items().start);
        let (top, span) = laid.row_span(sized);
        laid.scroll.top = TopRow::At(span.top(top));
        laid
    }

    /// The highest row on screen once the grid, as it is scrolled in a room, scrolls only as far as shows a row.
    pub fn top_row_showing(&self, row: i64, room: PatternRoom) -> i64 {
        let sized = self.sized_parts(room);
        let (top, shown) = self.row_span(&sized);
        let top = TopRow::At(shown.top(top));
        RowSpan { cursor: row, ..shown }.top(top)
    }

    /// The pattern laid out and drawn in a room.
    pub fn body(&self, room: PatternRoom) -> PageImage {
        let sized = self.sized_parts(room);
        self.laid_out_on(&sized).body_on(&sized)
    }

    fn body_on(&self, sized: &SizedParts<'_>) -> PageImage {
        let drawn = self.drawn(sized);
        let width = sized.body.width;
        let mut lines = drawn.lines_above();
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(drawn.grid.draw(&mut map));
        lines.extend(description_lines(&self.description(sized), drawn.lines_after_grid, width));
        let box_top = drawn.box_top();
        let mut box_map = Map::default();
        lines.extend(drawn.step_box.iter().flat_map(|step_box| step_box.draw(&mut box_map)));
        let mut drawing = Drawing::from_lines(&lines);
        drawing.line_kind = sized.line_kind;
        if let Some(overview) = &drawn.overview {
            overview.add_shapes(&mut drawing, OVERVIEW_TOP);
        }
        drawn.grid.add_shapes(&mut drawing, above);
        let rows_top = (above + drawn.grid.lines_over_rows()) as u32;
        drawing.rows_map = Some(drawn.rows.map(&drawn.grid.columns(), rows_top, width));
        if let Some(step_box) = &drawn.step_box {
            step_box.add_shapes(&mut drawing, box_top);
        }
        let map = if self.is_in_box { box_map.below(box_top) } else { map.below(above) };
        PageImage { drawing, map }
    }

    /// The sentence that describes the cursor's step.
    fn description(&self, sized: &SizedParts<'_>) -> String {
        let rows = &sized.parts.rows;
        let row = rows.cursor_row(&self.cursor, &sized.rows);
        rows.description(self.scope.song(), (row, self.cursor.step))
    }

    fn drawn_in(&self, room: PatternRoom) -> DrawnPattern {
        self.drawn(&self.sized_parts(room))
    }

    /// The cells of the grid drawn in a room, the pattern drawn once: the cell at a line and a dot across of its drawing;
    /// none where no cell is drawn there, such as on a label.
    pub fn spots(&self, room: PatternRoom) -> impl Fn(usize, u32) -> Option<RollSpot> {
        let drawn = self.drawn_in(room);
        move |line, x| drawn.grid.cell_at(line.checked_sub(drawn.height_above())?, x)
    }

    /// The cell of the box under the grid at a line and a column of the drawing: its row, by its place among the box's, and
    /// its step; none where no cell of the box is there.
    pub fn box_cell(
        &self,
        room: PatternRoom,
        (line, column): (usize, usize),
    ) -> Option<(usize, usize)> {
        let drawn = self.drawn_in(room);
        drawn.step_box.as_ref()?.cell_at(line.checked_sub(drawn.box_top())?, column)
    }

    /// The step of the whole pattern drawn small at a line and a dot across of the drawing; none off it.
    pub fn overview_step(&self, room: PatternRoom, line: usize, x: u32) -> Option<usize> {
        let overview = self.drawn_in(room).overview?;
        let is_on_line = (OVERVIEW_TOP..OVERVIEW_TOP + overview.line_count()).contains(&line);
        overview.step_at(x).filter(|_| is_on_line)
    }

    /// The step of the whole pattern drawn small a drag on it is over at a dot across, on whatever line, its first or
    /// last step past either end; none where it is not drawn.
    pub fn overview_step_toward(&self, room: PatternRoom, x: u32) -> Option<usize> {
        Some(self.drawn_in(room).overview?.step_toward(x))
    }

    /// The steps on screen, from the first to before the last.
    pub fn steps_on_screen(&self, room: PatternRoom) -> Range<usize> {
        let sized = self.sized_parts(room);
        let shown = sized.widths.steps_across(sized.body.width);
        let (first, last) = self.shown_steps(sized.step_count(), shown);
        first..last
    }

    /// The cell of the grid a drag of a note is on at a line and a dot across of its drawing, in a room: the cell drawn
    /// there, else past the steps drawn the step next beyond them; none past the pattern's steps.
    pub fn drag_spot(&self, room: PatternRoom, line: usize, x: u32) -> Option<RollSpot> {
        let sized = self.sized_parts(room);
        let drawn = self.drawn(&sized);
        let spot = drawn.grid.drag_cell_at(line.checked_sub(drawn.height_above())?, x)?;
        (spot.step < sized.step_count()).then_some(spot)
    }

    /// How the name of a row is drawn.
    fn label_kind(&self, parts: &PatternParts<'_>, row: i64, view: &GridView<'_>) -> LabelKind {
        let has_cursor = row == view.cursor_row && !self.is_in_box;
        if parts.chosen_row == Some(row) {
            LabelKind::Chosen
        } else if parts.rows.is_dim(row) && !has_cursor {
            LabelKind::Dim
        } else {
            LabelKind::Plain
        }
    }

    fn row_part(&self, parts: &PatternParts<'_>, row: i64, view: &GridView<'_>) -> RollPart {
        let (rows, steps) = (parts.rows.as_ref(), view.columns.span);
        let has_cursor = row == view.cursor_row && !self.is_in_box;
        let cursor_step = has_cursor.then_some(self.cursor.step);
        RollPart::Row(RollRow {
            row,
            label: rows.row_label(row),
            label_kind: self.label_kind(parts, row, view),
            steps: row_cells(rows, row, steps.first..steps.last, cursor_step),
            beats: steps.beats.clone(),
            starts_an_octave: rows.starts_an_octave(row),
            is_outside_drum_octave: rows.is_outside_drum_octave(row),
            chord_steps: rows.chord_steps(row),
            compared: rows.compared_on(row),
        })
    }

    /// The grid of some rows on the steps on screen.
    fn grid(&self, parts: &PatternParts<'_>, rows: &[i64], view: &GridView<'_>) -> RollGrid {
        let StepColumns { span, widths } = view.columns;
        let chords = ChordRow::new(&parts.rows.chords(), span);
        let mut lines = vec![RollPart::Top, RollPart::Chords(chords), RollPart::StepNumbers];
        lines.extend(rows.iter().map(|row| self.row_part(parts, *row, view)));
        RollGrid {
            parts: lines,
            first: span.first,
            last: span.last,
            cursor_step: self.cursor.step,
            beats: span.beats.clone(),
            glides: parts.rows.glides(),
            note_edges: parts.rows.note_edges(),
            widths,
        }
    }

    /// The box under the grid, its steps in line with the grid's; none where none is open.
    fn step_box(&self, sized: &SizedParts<'_>, columns: &StepColumns<'_>) -> Option<StepBox> {
        let shown = self.shown_box_rows(sized)?;
        let row = self.is_in_box.then_some(shown.cursor);
        let cursor = BoxCursor { step: self.cursor.step, row };
        Some(StepBox::new(sized.parts.box_rows.as_deref()?, shown, columns, cursor))
    }

    /// The line of what is on screen of what is partly hidden.
    fn places(&self, sized: &SizedParts<'_>, steps: StepSpan<'_>) -> Text {
        let shown = self.shown_box_rows(sized);
        let settings = shown.as_ref().map_or_else(String::new, settings_shown_text);
        let steps = steps_shown_text(sized.step_count(), steps.first, steps.last);
        places_line(&[steps, settings], sized.body.width)
    }

    /// The pattern as it is drawn, as it is laid out.
    fn drawn(&self, sized: &SizedParts<'_>) -> DrawnPattern {
        let SizedParts { parts, rows, widths, body, .. } = sized;
        let (first, last) = self.shown_steps(sized.step_count(), widths.steps_across(body.width));
        let beats = BeatSteps::of(parts.rows.pattern());
        let columns =
            StepColumns { span: StepSpan { first, last, beats: &beats }, widths: *widths };
        let height = self.height_over_box(sized);
        let across = (widths.label, columns.right_column());
        let overview = (sized.overview_lines(height) > 0)
            .then(|| Overview::new(parts.rows.as_ref(), &beats, first..last, across));
        let (top, span) = self.row_span(sized);
        let on_screen = span.on_screen(top);
        let cursor_row = parts.rows.cursor_row(&self.cursor, rows);
        let grid = self.grid(parts, &rows[on_screen.clone()], &GridView { columns, cursor_row });
        let has_note = |place: &usize| parts.rows.has_note(rows[*place]);
        let mut drawn = DrawnPattern {
            places: self.places(sized, columns.span),
            overview,
            grid,
            rows: MappedRows {
                on_screen,
                count: rows.len(),
                with_notes: (0..rows.len()).filter(has_note).collect(),
                octaves: parts.rows.octave_ends(rows),
            },
            lines_after_grid: 1,
            step_box: self.step_box(sized, &columns),
        };
        if drawn.box_top() + BLANK_LINES <= height {
            drawn.lines_after_grid += BLANK_LINES;
        }
        drawn
    }
}
