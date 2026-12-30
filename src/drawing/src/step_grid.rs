// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a grid of steps, such as a kit's voices or the settings under a piano roll: its labels and cells as text, and
//! its rules, the lines between its steps, its cursor and the step playing as shapes over the text.

use std::ops::Range;

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::note_settings::NoteSettings;

use crate::drawn::{DotArea, Drawing, PlayHeadSpan, Primitive, Role, ScrolledRows, DOTS_DOWN};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::note_bar::{corner_signs, note_bar};
use crate::pattern_grid::{
    row_down, row_line, step_numbers_line, PatternGridWidths, RuledLineKind, StepColumns,
    StepGridRow, StepSpan, EDGE_WIDTH,
};
use crate::text::Text;
use crate::whole_row_choice::WholeRowChoice;
use crate::SPACE;

pub enum StepGridPart {
    Rule(RuledLineKind),
    StepNumbers,
    /// Boxed, as a row is many times the size of the other parts.
    Row(Box<StepGridRow>),
    Choice(WholeRowChoice),
}

impl From<StepGridRow> for StepGridPart {
    fn from(row: StepGridRow) -> StepGridPart {
        StepGridPart::Row(Box::new(row))
    }
}

impl StepGridPart {
    /// The parts a grid with the numbers of its steps starts with: the frame's top, the numbers and the rule under them.
    pub fn head() -> Vec<StepGridPart> {
        vec![
            StepGridPart::Rule(RuledLineKind::Top),
            StepGridPart::StepNumbers,
            StepGridPart::Rule(RuledLineKind::Heading),
        ]
    }

    /// The parts of a grid of rows alone, in a frame of its own.
    pub fn framed(rows: impl IntoIterator<Item = impl Into<StepGridPart>>) -> Vec<StepGridPart> {
        let top = std::iter::once(StepGridPart::Rule(RuledLineKind::Top));
        let rows = rows.into_iter().map(Into::into);
        top.chain(rows).chain([StepGridPart::Rule(RuledLineKind::Bottom)]).collect()
    }

    /// The lines the part is drawn on.
    fn height(&self) -> usize {
        match self {
            StepGridPart::Rule(kind) => kind.height(),
            StepGridPart::StepNumbers | StepGridPart::Row(_) | StepGridPart::Choice(_) => 1,
        }
    }

    fn has_cursor(&self) -> bool {
        match self {
            StepGridPart::Row(row) => row.selected,
            StepGridPart::Choice(row) => row.is_selected,
            StepGridPart::Rule(_) | StepGridPart::StepNumbers => false,
        }
    }

    /// The dots down of the cell the cursor is on, the part drawn on a line; none where the cursor is on no cell of it.
    fn cursor_down(&self, line: u32) -> Option<(u32, u32)> {
        self.has_cursor().then(|| row_down(line))
    }

    /// Whether the part has a cell a step, which the lines between steps run down.
    fn has_cells(&self) -> bool {
        matches!(self, StepGridPart::StepNumbers | StepGridPart::Row(_))
    }

    fn is_row(&self) -> bool {
        matches!(self, StepGridPart::Row(_) | StepGridPart::Choice(_))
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
    /// The step the cursor is on, whose column is lit whether the cursor is in the grid or not.
    pub cursor_step: usize,
    pub beats: BeatSteps,
    pub widths: PatternGridWidths,
}

impl StepGrid {
    /// Where the grid's steps are across.
    fn columns(&self) -> StepColumns<'_> {
        StepColumns {
            span: StepSpan { first: self.first, last: self.last, beats: &self.beats },
            widths: self.widths,
        }
    }

    /// How many lines the grid is drawn on.
    pub fn height(&self) -> usize {
        self.parts.iter().map(StepGridPart::height).sum()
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

    /// Where the line of the moment playing can be, down the rows; none where the grid has no row.
    fn play_head(&self, placed: &[(u32, &StepGridPart)]) -> Option<PlayHeadSpan> {
        let mut rows = placed.iter().filter(|(_, part)| matches!(part, StepGridPart::Row(_)));
        let (first, _) = rows.clone().next()?;
        let (last, _) = rows.next_back()?;
        self.columns().play_head_span((*first, *last))
    }

    /// The grid's shapes over its text, which a drawing contains from a line: where the line of the moment playing can
    /// be, down its rows, unless a grid over it has it; the cursor's row and column lit; its rules and the frame's sides;
    /// the lines between its steps down its cells; and the cursor's frame.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let columns = self.columns();
        let placed = self.placed_parts(top as u32);
        drawing.play_head = drawing.play_head.take().or_else(|| self.play_head(&placed));
        let rules: Vec<(u32, RuledLineKind)> = placed
            .iter()
            .filter_map(|(line, part)| match part {
                StepGridPart::Rule(kind) => Some((kind.dot_down(*line), *kind)),
                _ => None,
            })
            .collect();
        let end = top + self.height();
        let cells = cells_span(&placed, &rules);
        if let Some(cells) = cells {
            let cursor = placed.iter().find_map(|(line, part)| part.cursor_down(*line));
            let lit = columns.cursor_lines(self.cursor_step, cursor, cells);
            drawing.primitives.extend(lit);
        }
        columns.add_frame(drawing, &rules, (top as u32, end as u32));
        if let Some(cells) = cells {
            let lines = columns.line_steps().filter_map(|step| columns.step_line(step, cells));
            drawing.primitives.extend(lines);
        }
        for (line, part) in &placed {
            let hits = self.placed_hits(part, *line);
            let bar = |(area, settings): &(DotArea, NoteSettings)| {
                note_bar(*area, area.width, settings, Role::Note)
            };
            drawing.primitives.extend(hits.iter().map(bar));
            let cursor = part.cursor_down(*line);
            let frame = cursor.map(|down| self.cursor_frame(part, down));
            drawing.primitives.extend(frame.into_iter().flatten());
            let signs = |(area, settings): &(DotArea, NoteSettings)| corner_signs(*area, settings);
            drawing.primitives.extend(hits.iter().flat_map(signs));
        }
        drawing.widen_to_shapes();
    }

    /// The cursor's frame in a part, down from a dot to a dot: around its choice, else around the cursor's step.
    fn cursor_frame(&self, part: &StepGridPart, down: (u32, u32)) -> Vec<Primitive> {
        let columns = self.columns();
        match part {
            StepGridPart::Choice(row) => {
                columns.cursor_frame_from_start(row.choice_width(&columns), down)
            }
            _ => columns.cursor_frame(self.cursor_step, down),
        }
    }

    /// The hits of a part on screen, on a line of the drawing, each with the area of its bar.
    fn placed_hits(&self, part: &StepGridPart, line: u32) -> Vec<(DotArea, NoteSettings)> {
        let StepGridPart::Row(row) = part else { return Vec::new() };
        let columns = self.columns();
        row.hits
            .iter()
            .filter_map(|(step, settings)| Some((columns.cell_bar_area(*step, line)?, *settings)))
            .collect()
    }

    /// The row and step of the cell drawn at a line of the grid, from its top, and a column, from its left, the line at a
    /// step's left counted as the step's: the row counted among the grid's rows, from its first; the cursor's step in a
    /// row with one choice; none on a rule or a label.
    pub fn cell_at(&self, line: usize, column: usize) -> Option<(usize, usize)> {
        let mut rows = self.row_parts().enumerate();
        let (place, part) =
            rows.find_map(|(place, (top, part))| (top == line).then_some((place, part)))?;
        let step = (self.first..self.last).find(|step| self.is_cell_at(*step, column))?;
        let has_one_choice = matches!(part, StepGridPart::Choice(_));
        Some((place, if has_one_choice { self.cursor_step } else { step }))
    }

    /// The rows on screen of a grid whose rows scroll, drawn from a line of a drawing: those of a range of a count of
    /// rows; none on a grid of no rows.
    pub fn scrolled_rows(
        &self,
        top: usize,
        shown: Range<usize>,
        count: usize,
    ) -> Option<ScrolledRows> {
        let (first, _) = self.row_parts().next()?;
        Some(self.columns().scrolled_rows((top + first) as u32, shown, count))
    }

    /// The grid's rows, each with the line it is drawn on, from the grid's top.
    fn row_parts(&self) -> impl Iterator<Item = (usize, &StepGridPart)> + '_ {
        let rows = self.placed_parts(0).into_iter().filter(|(_, part)| part.is_row());
        rows.map(|(top, part)| (top as usize, part))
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
            StepGridPart::StepNumbers => vec![step_numbers_line(columns.span, self.widths)],
            StepGridPart::Row(row) => vec![row_line(row, self.widths)],
            StepGridPart::Choice(row) => vec![row.line(&columns)],
        }
    }

    /// The cell or the choice the cursor is on in a part drawn on a line; none where the cursor is not in the part.
    fn cursor_cell(&self, part: &StepGridPart, line: usize) -> Option<WidgetArea> {
        let (step, width) = match part {
            StepGridPart::Choice(row) => (self.first, row.choice_width(&self.columns())),
            _ => (self.cursor_step, self.widths.cell),
        };
        let left = self.widths.cell_column(self.first, step)?;
        let size = Size { width, height: 1 };
        part.has_cursor().then_some(WidgetArea { left, top: line, size })
    }
}

impl StepGrid {
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for part in &self.parts {
            if let Some(area) = self.cursor_cell(part, lines.len()) {
                map.mark_cursor(area);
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
    use crate::pattern_grid::{line_middle, LabelKind};

    /// The roles of the lines a grid of steps draws down between its steps, from the lightest to the heaviest.
    const STEP_LINE_ROLES: [Role; 4] =
        [Role::StepLine, Role::BeatLine, Role::GroupLine, Role::BarLine];

    /// The value the cursor's cell shows.
    const CURSOR_VALUE: i64 = 7;

    fn row_with_cursor() -> StepGridPart {
        let steps = 4;
        let shown =
            |step| if step == CURSOR_STEP { CURSOR_VALUE.to_string() } else { String::new() };
        StepGridPart::Row(Box::new(StepGridRow {
            label: "Velocity".to_string(),
            label_kind: LabelKind::Plain,
            cells: (0..steps).map(shown).collect(),
            first: 0,
            selected: true,
            blocked: Vec::new(),
            inherited: Vec::new(),
            hits: Vec::new(),
        }))
    }

    fn grid_of(parts: Vec<StepGridPart>) -> StepGrid {
        let (label_width, last) = (10, 4);
        StepGrid {
            parts,
            first: 0,
            last,
            cursor_step: CURSOR_STEP,
            beats: BeatSteps::default(),
            widths: PatternGridWidths::with_label(label_width),
        }
    }

    fn grid_with_cursor() -> StepGrid {
        let top = StepGridPart::Rule(RuledLineKind::Top);
        grid_of(vec![top, StepGridPart::StepNumbers, row_with_cursor()])
    }

    fn drawn(grid: &StepGrid) -> Drawing {
        let mut drawing = Drawing::from_lines(&grid.draw(&mut Map::default()));
        grid.add_shapes(&mut drawing, 0);
        drawing
    }

    const CURSOR_STEP: usize = 2;
    /// The line the grid's one row is on: under the top rule and the step numbers.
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
        let drawing = drawn(&grid);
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
        let drawing = drawn(&grid);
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
        let drawing = drawn(&grid_with_cursor());
        let span = drawing.play_head.expect("where the play head can stand");
        assert_eq!((span.top, span.bottom), (ROW_LINE * DOTS_DOWN, (ROW_LINE + 1) * DOTS_DOWN));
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
        let mut parts = StepGridPart::head();
        let inner = || StepGridPart::Rule(RuledLineKind::Inner);
        let row = row_with_cursor;
        parts.extend([row(), row(), row(), inner(), row(), inner(), row()]);
        parts.push(StepGridPart::Rule(RuledLineKind::Bottom));
        let grid = grid_of(parts);
        let drawing = drawn(&grid);
        let frames = drawing.boxes_of(Role::Cursor);
        let expected = (ROW_LINE..).zip(&frames).map(|(line, _)| (line * DOTS_DOWN, DOTS_DOWN));
        let placed = frames.iter().map(|frame| (frame.top, frame.height));
        assert!(placed.eq(expected), "each row a line under the one before: {frames:?}");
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
        let drawing = drawn(&grid);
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
        let shown = map.cursor_text(&lines);
        assert_eq!(shown.trim(), CURSOR_VALUE.to_string(), "{shown}");
    }
}
