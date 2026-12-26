// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a grid of steps, the pattern editor's rows view and a kit's grid: its labels and cells as text, and its
//! rules, the lines between its steps, its cursor and the step playing as shapes over the text.

use std::ops::Range;

use llamatron_model::objects::pattern::beat_steps::BeatSteps;

use crate::drawn::{Drawing, PlayHeadSpan, ScrolledRows, DOTS_DOWN};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::pattern_grid::{
    cell_down, line_middle, row_lines, step_numbers_line, LabelKind, PatternGridWidths, RowLines,
    RuledLineKind, StepColumns, StepSpan, EDGE_WIDTH,
};
use crate::text::Text;
use crate::vertical_gauge::bar_box;
use crate::SPACE;

/// The lines between a row's gauge and its value, where the rule under the gauge stands.
pub const GAUGE_RULE_LINES: usize = 1;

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
            StepGridPart::Rule(_) | StepGridPart::StepNumbers => 1,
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

    /// The line of the rule under a row's gauge, the part drawn from a line; none on a part with no gauge.
    fn gauge_rule(&self, top: u32) -> Option<u32> {
        match self {
            StepGridPart::Row(row) => row.gauge_rule(top),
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

/// The dots down a grid's lines of cells, from the first to the last, each end reaching the middle of a rule next to it;
/// none where no part has cells.
fn cells_span(
    placed: &[(u32, &StepGridPart)],
    rules: &[(u32, RuledLineKind)],
) -> Option<(u32, u32)> {
    let cells = placed.iter().filter(|(_, part)| part.has_cells());
    let mut lines = cells.flat_map(|(line, part)| *line..line + part.height() as u32);
    let first = lines.next()?;
    let last = lines.last().unwrap_or(first);
    let is_rule = |line: u32| rules.iter().any(|(at, _)| *at == line);
    let top =
        if first > 0 && is_rule(first - 1) { line_middle(first - 1) } else { first * DOTS_DOWN };
    let bottom = if is_rule(last + 1) { line_middle(last + 1) } else { (last + 1) * DOTS_DOWN };
    Some((top, bottom))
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
    /// stand, down its rows; the cursor's row and column lit; its rules and the frame's sides; the lines between its
    /// steps down its cells, reaching the middle of a rule next to them; and the cursor's frame.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let columns = self.columns();
        let placed = self.placed_parts(top as u32);
        drawing.play_head = self.play_head(&placed);
        let rules: Vec<(u32, RuledLineKind)> = placed
            .iter()
            .filter_map(|(line, part)| match part {
                StepGridPart::Rule(kind) => Some((*line, *kind)),
                _ => None,
            })
            .collect();
        let end = placed.last().map_or(top as u32, |(line, part)| line + part.height() as u32);
        let gauge_rules = placed.iter().filter_map(|(line, part)| part.gauge_rule(*line));
        let rule_lines: Vec<u32> = rules.iter().map(|(line, _)| *line).chain(gauge_rules).collect();
        let down = |at: u32| cell_down(at, |line| rule_lines.contains(&line));
        let cells = cells_span(&placed, &rules);
        if let Some(cells) = cells {
            let cursor = placed.iter().find_map(|(line, part)| part.cursor_line(*line).map(down));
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
            let filled =
                row.filled.iter().filter_map(|(step, role)| columns.cell_box(*step, *line, *role));
            drawing.primitives.extend(filled);
            let frame =
                part.cursor_line(*line).map(|at| columns.cursor_frame(self.cursor_step, down(at)));
            drawing.primitives.extend(frame.into_iter().flatten());
        }
        drawing.widen_to_shapes();
    }

    /// The bars of a row's gauge, a box on each line a step's bar fills, and the rule under the gauge, through the
    /// middle of the line after it; the row's first line on a line of the drawing.
    fn add_gauge(&self, drawing: &mut Drawing, row: &RowLines, top: u32) {
        let columns = self.columns();
        if let Some(rule) = row.gauge_rule(top) {
            let role = RuledLineKind::Inner.role();
            drawing.primitives.push(columns.across(line_middle(rule), role));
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
            StepGridPart::Rule(_) => vec![Text::plain(&SPACE.repeat(columns.right_column() + 1))],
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
    use super::*;
    use crate::drawn::Role;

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
            filled: Vec::new(),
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
    fn the_grids_text_draws_no_box_character_its_rules_and_step_lines_being_lines() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        assert!(!drawing.has_box_character(), "{:?}", drawing.lines);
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
    fn the_cursor_outlines_its_cell_and_inverts_nothing() {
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
        assert_eq!(drawing.runs_of(Role::Cursor).count(), 0);
    }

    #[test]
    fn the_play_head_runs_down_the_rows() {
        let grid = grid_with_cursor();
        let drawing = grid.drawing(&[], &mut Map::default());
        let span = drawing.play_head.expect("where the play head can stand");
        assert_eq!((span.top, span.bottom), (ROW_LINE * DOTS_DOWN, (ROW_LINE + 1) * DOTS_DOWN));
    }

    /// The grid under a section's heading goes on from the heading above, so its sides and its step lines start at
    /// its top; the rule closing a box under a closed section meets no step line.
    #[test]
    fn a_cut_grid_carries_its_lines_on_from_its_top_and_a_closing_rule_alone_has_no_step_lines() {
        let grid = grid_with_cursor();
        let mut parts = grid_with_cursor().parts;
        let row = parts.pop().expect("the row");
        let rows = grid.with_parts(vec![row, StepGridPart::Rule(RuledLineKind::Bottom)]);
        let drawing = rows.drawing(&[], &mut Map::default());
        let foot = line_middle(1);
        assert_eq!(side_spans(&drawing), vec![(0, foot); SIDES]);
        assert_eq!(step_line_spans(&drawing), vec![(0, foot); grid.columns().line_steps().count()]);
        let closing = grid.with_parts(vec![StepGridPart::Rule(RuledLineKind::Bottom)]);
        let drawing = closing.drawing(&[], &mut Map::default());
        assert_eq!(side_spans(&drawing), vec![(0, line_middle(0)); SIDES]);
        assert!(step_line_spans(&drawing).is_empty());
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
            filled: Vec::new(),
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
