// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a grid of steps, the pattern editor's rows view and a kit's grid: its labels and cells as text, and its
//! rules, the lines between its steps, its cursor and the step playing as shapes over the text.

use std::ops::Range;

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::note_settings::NoteSettings;

use crate::drawn::{DotArea, Drawing, PlayHeadSpan, Role, ScrolledRows, DOTS_DOWN};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::note_bar::{corner_signs, note_bar};
use crate::pattern_grid::{
    row_down, row_lines, step_numbers_line, LabelKind, PatternGridWidths, RowLines, RuledLineKind,
    StepColumns, StepSpan, EDGE_WIDTH,
};
use crate::text::Text;
use crate::vertical_gauge::bar_box;
use crate::SPACE;

pub enum StepGridPart {
    Rule(RuledLineKind),
    StepNumbers,
    /// Boxed, as a row is many times the size of the other parts.
    Row(Box<RowLines>),
}

impl StepGridPart {
    /// The parts every grid of steps starts with: the frame's top, the step numbers and the rule under them.
    pub fn head() -> Vec<StepGridPart> {
        vec![
            StepGridPart::Rule(RuledLineKind::Top),
            StepGridPart::StepNumbers,
            StepGridPart::Rule(RuledLineKind::Heading),
        ]
    }

    /// The lines the part is drawn on.
    fn height(&self) -> usize {
        match self {
            StepGridPart::Rule(kind) => kind.height(),
            StepGridPart::StepNumbers => 1,
            StepGridPart::Row(row) => row.labels.len(),
        }
    }

    pub fn is_heading(&self) -> bool {
        matches!(self, StepGridPart::Row(row) if row.heading)
    }

    /// The line of the cell the cursor is on, the part drawn from a line; none where the cursor is on no cell of it.
    fn cursor_line(&self, top: u32) -> Option<u32> {
        match self {
            StepGridPart::Row(row) => row.selected.map(|at| top + at as u32),
            StepGridPart::Rule(_) | StepGridPart::StepNumbers => None,
        }
    }

    /// Whether the part's lines hold cells, which the lines between steps run down: the step numbers or a row that is
    /// not a heading.
    fn has_cells(&self) -> bool {
        match self {
            StepGridPart::StepNumbers => true,
            StepGridPart::Row(row) => !row.heading,
            StepGridPart::Rule(_) => false,
        }
    }
}

/// The dots down a grid's lines of cells, from the frame's top, else from the first of them, to the foot of the last;
/// none where no part has cells.
fn cells_span(
    placed: &[(u32, &StepGridPart)],
    rules: &[(u32, RuledLineKind)],
) -> Option<(u32, u32)> {
    let mut cells = placed.iter().filter(|(_, part)| part.has_cells());
    let (first, _) = cells.clone().next()?;
    let (last, part) = cells.next_back()?;
    let frame_top = rules.iter().find(|(_, kind)| *kind == RuledLineKind::Top);
    let top = frame_top.map_or(first * DOTS_DOWN, |(down, _)| *down);
    Some((top, (last + part.height() as u32) * DOTS_DOWN))
}

/// `first` to `last` are the steps on screen.
pub struct StepGrid {
    pub parts: Vec<StepGridPart>,
    pub first: usize,
    pub last: usize,
    /// The step the cursor is on, whose column is lit in every part of a grid cut into sections.
    pub cursor_step: usize,
    pub beats: BeatSteps,
    pub widths: PatternGridWidths,
}

impl StepGrid {
    /// Where the grid's steps stand across.
    fn columns(&self) -> StepColumns<'_> {
        StepColumns {
            span: StepSpan { first: self.first, last: self.last, beats: &self.beats },
            widths: self.widths,
        }
    }

    /// A grid of the same steps made of other parts, such as a section's.
    pub fn with_parts(&self, parts: Vec<StepGridPart>) -> StepGrid {
        StepGrid {
            parts,
            first: self.first,
            last: self.last,
            cursor_step: self.cursor_step,
            beats: self.beats.clone(),
            widths: self.widths,
        }
    }

    /// The grid's parts, each with the line it starts on from a line of a drawing.
    fn placed_parts(&self, top: u32) -> Vec<(u32, &StepGridPart)> {
        let placed = self.parts.iter().scan(top, |line, part| {
            let at = *line;
            *line += part.height() as u32;
            Some((at, part))
        });
        placed.collect()
    }

    /// The grid drawn under lines of text: its text with the roles of its runs, and its shapes; the map told where the
    /// cursor's cell is drawn.
    pub fn drawing(&self, above: &[Text], map: &mut Map) -> Drawing {
        let mut lines = above.to_vec();
        lines.extend(self.draw(map));
        let mut drawing = Drawing::from_lines(&lines);
        self.add_shapes(&mut drawing, above.len());
        drawing
    }

    /// The drawing of the rule that closes a grid under a closed section: the rule along the top of a blank line, since a
    /// rule takes no line of its own.
    pub fn closing_drawing(&self) -> Drawing {
        let mut drawing = Drawing::from_lines(&[Text::default()]);
        self.add_shapes(&mut drawing, 0);
        drawing
    }

    /// Where the line of the moment playing can be, down the rows that are no headings; none where the grid has no such
    /// row.
    fn play_head(&self, placed: &[(u32, &StepGridPart)]) -> Option<PlayHeadSpan> {
        let is_row = |part: &StepGridPart| matches!(part, StepGridPart::Row(row) if !row.heading);
        let mut rows = placed.iter().filter(|(_, part)| is_row(part));
        let (first, _) = rows.clone().next()?;
        let (last, part) = rows.next_back()?;
        self.columns().play_head_span((*first, last + part.height() as u32 - 1))
    }

    /// The grid's shapes over its text, which a drawing holds from a line: where the line of the moment playing can
    /// be, down its rows; the cursor's row and column lit; its rules and the frame's sides; the lines between its steps
    /// down its cells; and the cursor's frame.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let columns = self.columns();
        let placed = self.placed_parts(top as u32);
        drawing.play_head = self.play_head(&placed);
        let rules: Vec<(u32, RuledLineKind)> = placed
            .iter()
            .filter_map(|(line, part)| match part {
                StepGridPart::Rule(kind) => Some((kind.dot_down(*line), *kind)),
                _ => None,
            })
            .collect();
        let end = placed.last().map_or(top as u32, |(line, part)| line + part.height() as u32);
        let cells = cells_span(&placed, &rules);
        if let Some(cells) = cells {
            let row = |(line, part): &(u32, &StepGridPart)| part.cursor_line(*line).map(row_down);
            let cursor = placed.iter().find_map(row);
            let lit = columns.cursor_lines(self.cursor_step, cursor, cells);
            drawing.primitives.extend(lit);
        }
        columns.add_frame(drawing, &rules, (top as u32, end));
        if let Some(cells) = cells {
            let lines = columns.line_steps().filter_map(|step| columns.step_line(step, cells));
            drawing.primitives.extend(lines);
        }
        for (line, part) in &placed {
            let StepGridPart::Row(row) = part else { continue };
            self.add_gauge(drawing, row, *line);
            let hits = self.placed_hits(row, *line);
            let bar =
                |(area, settings): &(DotArea, NoteSettings)| note_bar(*area, settings, Role::Note);
            drawing.primitives.extend(hits.iter().map(bar));
            let cursor = part.cursor_line(*line).map(row_down);
            let frame = cursor.map(|down| columns.cursor_frame(self.cursor_step, down));
            drawing.primitives.extend(frame.into_iter().flatten());
            let signs = |(area, settings): &(DotArea, NoteSettings)| corner_signs(*area, settings);
            drawing.primitives.extend(hits.iter().flat_map(signs));
        }
        drawing.widen_to_shapes();
    }

    /// The hits of a row on screen, its first line on a line of the drawing, each with the area of its bar.
    fn placed_hits(&self, row: &RowLines, top: u32) -> Vec<(DotArea, NoteSettings)> {
        let columns = self.columns();
        row.hits
            .iter()
            .filter_map(|(step, settings)| Some((columns.cell_bar_area(*step, top)?, *settings)))
            .collect()
    }

    /// The bars of a row's gauge, a box on each line a step's bar fills, and the rule under the gauge, where its last
    /// line ends; the row's first line on a line of the drawing.
    fn add_gauge(&self, drawing: &mut Drawing, row: &RowLines, top: u32) {
        let columns = self.columns();
        if let Some(rule) = row.gauge_rule(top) {
            let role = RuledLineKind::Inner.role();
            drawing.primitives.push(columns.across(rule, role));
        }
        for (step, fills) in (row.first..).zip(&row.gauge) {
            let Some(column) = columns.cell_column(step) else { continue };
            let bars = (top..)
                .zip(fills)
                .filter_map(|(line, fill)| bar_box(*fill, line, (column, self.widths.cell)));
            drawing.primitives.extend(bars);
        }
    }

    /// The lines the grid draws its section headings on, from its top.
    pub fn heading_lines(&self) -> Vec<usize> {
        self.placed_parts(0)
            .into_iter()
            .filter(|(_, part)| part.is_heading())
            .map(|(line, _)| line as usize)
            .collect()
    }

    /// The row and step of the cell drawn at a line of the grid, from its top, and a column, from its left, the line at a
    /// step's left counted as the step's: the row counted among the grid's rows, from its first; none on a rule, a
    /// heading or a label.
    pub fn cell_at(&self, line: usize, column: usize) -> Option<(usize, usize)> {
        let (row, (_, lines)) = self
            .rows()
            .enumerate()
            .find(|(_, (top, lines))| (*top..top + lines.labels.len()).contains(&line))?;
        let step = (self.first..self.last).find(|step| self.is_cell_at(*step, column))?;
        (!lines.heading).then_some((row, step))
    }

    /// The line a row's first line is drawn on, from the grid's top, the row counted among the grid's rows from its
    /// first; none past the last.
    pub fn row_top(&self, row: usize) -> Option<usize> {
        self.rows().nth(row).map(|(top, _)| top)
    }

    /// The rows on screen of a grid whose first rows, a line each, scroll by themselves, drawn from a line of a drawing:
    /// those of a range of a count of rows; none on a grid of no rows.
    pub fn scrolled_rows(
        &self,
        top: usize,
        shown: Range<usize>,
        count: usize,
    ) -> Option<ScrolledRows> {
        let first = top + self.row_top(0)?;
        Some(self.columns().scrolled_rows(first as u32, shown, count))
    }

    /// The grid's rows from its first, each with the line its first line is drawn on.
    fn rows(&self) -> impl Iterator<Item = (usize, &RowLines)> {
        self.placed_parts(0).into_iter().filter_map(|(top, part)| match part {
            StepGridPart::Row(row) => Some((top as usize, &**row)),
            _ => None,
        })
    }

    /// Whether a step's cell, or the line at its left, is drawn across a column.
    fn is_cell_at(&self, step: usize, column: usize) -> bool {
        let left = self.widths.cell_column(self.first, step);
        left.is_some_and(|left| (left - EDGE_WIDTH..left + self.widths.cell).contains(&column))
    }

    fn part_lines(&self, part: &StepGridPart) -> Vec<Text> {
        let columns = self.columns();
        match part {
            StepGridPart::Rule(kind) => {
                vec![Text::plain(&SPACE.repeat(columns.right_column() + 1)); kind.height()]
            }
            StepGridPart::StepNumbers => {
                vec![step_numbers_line(columns.span, self.widths)]
            }
            StepGridPart::Row(row) => row_lines(row, self.widths),
        }
    }

    fn cursor_cell(&self, row: &RowLines, top: usize) -> Option<WidgetArea> {
        if row.heading {
            return self.cursor_heading(row, top);
        }
        let line = row.selected?;
        Some(WidgetArea {
            left: self.widths.cell_column(self.first, self.cursor_step)?,
            top: top + line,
            size: Size { width: self.widths.cell, height: 1 },
        })
    }

    /// Where a section heading the cursor stands on is drawn: its label, which the page draws reversed, since a
    /// heading has no cells.
    fn cursor_heading(&self, row: &RowLines, top: usize) -> Option<WidgetArea> {
        let line = row.label_kinds.iter().position(|kind| matches!(kind, LabelKind::Reversed))?;
        Some(WidgetArea {
            left: 0,
            top: top + line,
            size: Size { width: self.widths.label, height: 1 },
        })
    }
}

impl StepGrid {
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for part in &self.parts {
            if let StepGridPart::Row(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.mark_cursor(area);
                }
            }
            lines.extend(self.part_lines(part));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::pattern_grid::line_middle;

    /// The roles of the lines a grid of steps draws down between its steps, from the lightest to the heaviest.
    const STEP_LINE_ROLES: [Role; 4] =
        [Role::StepLine, Role::BeatLine, Role::GroupLine, Role::BarLine];

    /// The value the cursor's cell shows.
    const CURSOR_VALUE: i64 = 7;

    fn grid_with_cursor() -> StepGrid {
        let (first, last, steps) = (0, 4, 4);
        let cursor_step = CURSOR_STEP;
        let cells = (0..steps)
            .map(|step| {
                let shown =
                    if step == cursor_step { CURSOR_VALUE.to_string() } else { String::new() };
                vec![shown]
            })
            .collect();
        let row = RowLines {
            labels: vec!["Degree".to_string()],
            label_kinds: vec![LabelKind::Plain],
            heading: false,
            cells,
            first,
            last,
            selected: Some(0),
            blocked: Vec::new(),
            inherited: Vec::new(),
            gauge: Vec::new(),
            hits: Vec::new(),
        };
        let label_width = 10;
        StepGrid {
            parts: vec![
                StepGridPart::Rule(RuledLineKind::Top),
                StepGridPart::StepNumbers,
                StepGridPart::Row(Box::new(row)),
            ],
            first,
            last,
            cursor_step,
            beats: BeatSteps::default(),
            widths: PatternGridWidths::with_label(label_width),
        }
    }

    const CURSOR_STEP: usize = 2;
    /// The line the grid's one row stands on: under the top rule and the step numbers.
    const ROW_LINE: u32 = 2;
    /// A grid frame's sides, at its left and its right.
    const SIDES: usize = 2;

    /// The spans down of the lines at the left of the steps, whatever their role.
    fn step_line_spans(drawing: &Drawing) -> Vec<(u32, u32)> {
        let lines = STEP_LINE_ROLES.iter().flat_map(|role| drawing.lines_of(*role));
        lines.map(|(from, to)| (from.y, to.y)).collect()
    }

    /// The spans down of the frame's sides.
    fn side_spans(drawing: &Drawing) -> Vec<(u32, u32)> {
        let sides =
            drawing.lines_of(Role::GridFrame).into_iter().filter(|(from, to)| from.x == to.x);
        sides.map(|(from, to)| (from.y, to.y)).collect()
    }

    #[test]
    fn the_grids_sides_and_step_lines_run_from_the_top_rule_down_its_rows() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        let (top, foot) = (line_middle(0), (ROW_LINE + 1) * DOTS_DOWN);
        assert_eq!(
            side_spans(&drawing),
            vec![(top, foot); SIDES],
            "the sides go on below the grid's last row"
        );
        let lines = grid.columns().line_steps().count();
        assert_eq!(
            step_line_spans(&drawing),
            vec![(top, foot); lines],
            "from the top rule down the rows"
        );
    }

    #[test]
    fn the_cursor_outlines_its_cell() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        let outline = drawing.boxes_of(Role::Cursor);
        assert_eq!(outline.len(), 1);
        let left = grid.columns().cell_dot(CURSOR_STEP).expect("the step on screen");
        assert!(
            outline[0].left < left
                && outline[0].left + outline[0].width > left + grid.columns().cell_dots()
        );
        assert_eq!((outline[0].top, outline[0].height), (ROW_LINE * DOTS_DOWN, DOTS_DOWN));
    }

    #[test]
    fn the_play_head_runs_down_the_rows() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        let span = drawing.play_head.expect("where the play head can stand");
        assert_eq!((span.top, span.bottom), (ROW_LINE * DOTS_DOWN, (ROW_LINE + 1) * DOTS_DOWN));
    }

    /// The grid under a section's heading continues from the heading above, so its sides and its step lines start at
    /// its top and end at the rule under its last row; the rule closing a box under a closed section meets no line.
    #[test]
    fn a_cut_grid_carries_its_lines_on_from_its_top_and_a_closing_rule_alone_has_no_step_lines() {
        let grid = grid_with_cursor();
        let mut parts = grid_with_cursor().parts;
        let row = parts.pop().expect("the row");
        let rows = grid.with_parts(vec![row, StepGridPart::Rule(RuledLineKind::Bottom)]);
        let drawing = rows.drawing(&[], &mut Map::default());
        let foot = DOTS_DOWN;
        assert_eq!(side_spans(&drawing), vec![(0, foot); SIDES]);
        assert_eq!(step_line_spans(&drawing), vec![(0, foot); grid.columns().line_steps().count()]);
        let closing = grid.with_parts(vec![StepGridPart::Rule(RuledLineKind::Bottom)]);
        let drawing = closing.closing_drawing();
        assert_eq!(rules_down(&drawing), vec![0], "one rule, under the heading");
        assert!(!drawing.lines.is_empty(), "the drawing has a line to be drawn in");
        assert!(side_spans(&drawing).is_empty() && step_line_spans(&drawing).is_empty());
    }

    /// The dots down of the rules across a grid, in order.
    fn rules_down(drawing: &Drawing) -> Vec<u32> {
        let roles = [Role::GridFrame, Role::GridLine];
        let lines = roles.iter().flat_map(|role| drawing.lines_of(*role));
        let across = lines.filter(|(from, to)| from.y == to.y).map(|(from, _)| from.y);
        across.collect::<BTreeSet<u32>>().into_iter().collect()
    }

    /// The rows next to the rules over, between and under them are as tall as the rows with none beside them, and the
    /// cell under the pointer on each line is the row's drawn there.
    #[test]
    fn every_row_is_as_tall_as_any_other_beside_a_rule_or_not() {
        let grid = grid_with_cursor();
        let row = || grid_with_cursor().parts.pop().expect("the row");
        let mut parts = StepGridPart::head();
        let inner = || StepGridPart::Rule(RuledLineKind::Inner);
        parts.extend([row(), row(), row(), inner(), row(), inner(), row()]);
        parts.push(StepGridPart::Rule(RuledLineKind::Bottom));
        let grid = grid.with_parts(parts);
        let drawing = grid.drawing(&[], &mut Map::default());
        let frames = drawing.boxes_of(Role::Cursor);
        let expected = (ROW_LINE..).zip(&frames).map(|(line, _)| (line * DOTS_DOWN, DOTS_DOWN));
        let drawn = frames.iter().map(|frame| (frame.top, frame.height));
        assert!(drawn.eq(expected), "each row a line under the one before: {frames:?}");
        let foot = drawing.lines.len() as u32 * DOTS_DOWN;
        assert_eq!(rules_down(&drawing).last(), Some(&foot), "the grid ends under its last row");
        let column = grid.widths.cell_column(grid.first, CURSOR_STEP).expect("the cursor's cell");
        for row in 0..frames.len() {
            let cell = grid.cell_at(ROW_LINE as usize + row, column);
            assert_eq!(cell, Some((row, CURSOR_STEP)));
        }
    }

    /// Every step's number and every cell of a row is centered across its cell, at the cell's own column.
    #[test]
    fn each_steps_number_and_cell_is_centered_across_its_cell() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        let lines = [ROW_LINE - 1, ROW_LINE];
        for line in lines {
            let columns: Vec<u32> = drawing
                .centered
                .iter()
                .filter(|cell| cell.line == line)
                .map(|cell| cell.column)
                .collect();
            let expected: Vec<u32> = (grid.first..grid.last)
                .filter_map(|step| grid.columns().cell_column(step))
                .map(|column| column as u32)
                .collect();
            assert_eq!(columns, expected, "line {line}");
        }
        let width = grid.widths.cell as u32;
        assert!(drawing.centered.iter().all(|cell| cell.width == width));
    }

    #[test]
    fn the_grid_reports_where_the_cursors_cell_is_drawn() {
        let grid = grid_with_cursor();
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let drawn = map.cursor_text(&lines);
        assert_eq!(drawn.trim(), CURSOR_VALUE.to_string(), "{drawn}");
    }

    #[test]
    fn the_grid_reports_a_section_heading_under_the_cursor_as_the_cursors_place() {
        let (first, last) = (0, 4);
        let heading = "▾ Advanced";
        let row = RowLines {
            labels: vec![heading.to_string()],
            label_kinds: vec![LabelKind::Reversed],
            heading: true,
            cells: Vec::new(),
            first,
            last,
            selected: None,
            blocked: Vec::new(),
            inherited: Vec::new(),
            gauge: Vec::new(),
            hits: Vec::new(),
        };
        let label_width = 16;
        let grid = StepGrid {
            parts: vec![StepGridPart::StepNumbers, StepGridPart::Row(Box::new(row))],
            first,
            last,
            cursor_step: CURSOR_STEP,
            beats: BeatSteps::default(),
            widths: PatternGridWidths::with_label(label_width),
        };
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let place = map.cursor().expect("the heading under the cursor is reported");
        assert!(lines[place.top].text().contains(heading), "{}", lines[place.top].text());
    }
}
