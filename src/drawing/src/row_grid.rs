// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the grid of a one-row editor, such as a groove's cells or an arpeggiator's offsets: its labels and cells as
//! text, and its frame, the lines between its cells, its gauge's bars and its cursor as shapes under the text.

use crate::drawn::{Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::pattern_grid::{cell_outline, column_middle, line_middle, ruled_frame, RuledLineKind};
use crate::text::{cell_width, Text};
use crate::theme::style_of;
use crate::vertical_gauge::{bar_box, GaugeFill};
use crate::{fit, SPACE};

pub const LABEL_WIDTH: usize = 8;
const BAR_WIDTH: usize = 1;
/// The column a row's first cell starts at: after the bar, the label and the bar after it.
const FIRST_CELL_LEFT: usize = BAR_WIDTH + LABEL_WIDTH + BAR_WIDTH;
const HEADING_GAP: &str = " ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingStyle {
    Dim,
    Bold,
    Plain,
}

impl HeadingStyle {
    fn role(self) -> Role {
        match self {
            HeadingStyle::Dim => Role::Remark,
            HeadingStyle::Bold => Role::Heading,
            HeadingStyle::Plain => Role::Plain,
        }
    }
}

pub enum RowGridLine {
    Heading {
        text: String,
        style: HeadingStyle,
        steps_text: String,
    },
    Rule(RuledLineKind),
    Row {
        label: String,
        cells: Vec<(usize, String)>,
        selected: Option<usize>,
        bold: bool,
    },
    /// A line of a gauge, unlabeled: how much of it each cell's bar fills, from the first cell.
    Gauge(Vec<GaugeFill>),
}

/// The steps a one-row editor shows: the first, and the one past the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRowSteps {
    pub first: usize,
    pub last: usize,
}

impl VisibleRowSteps {
    /// The steps of a row of a count shown where there is room for some, a room's worth at a time, those around the
    /// cursor's step, the last as many as the first.
    pub fn around(count: usize, step: usize, room: usize) -> VisibleRowSteps {
        let shown = room.max(1);
        let first = (step / shown * shown).min(count.saturating_sub(shown));
        VisibleRowSteps { first, last: (first + shown).min(count) }
    }

    /// How many steps are shown.
    pub fn count(&self) -> usize {
        self.last - self.first
    }
}

/// A one-row editor's lines, with the width of a cell and how many cells a row shows.
pub struct RowGrid {
    pub lines: Vec<RowGridLine>,
    pub cell_width: usize,
    pub count: usize,
}

impl RowGrid {
    /// A line's text: a heading; a row's label and cells, the places of the lines at its ends and between its cells
    /// left blank for their shapes; nothing on a rule or a gauge's line, which are shapes alone.
    fn line(&self, line: &RowGridLine, width: usize) -> Text {
        match line {
            RowGridLine::Rule(_) | RowGridLine::Gauge(_) => Text::default(),
            RowGridLine::Row { .. } => self.row_line(line),
            RowGridLine::Heading { text, style, steps_text } => {
                heading_line(text, *style, steps_text, width)
            }
        }
    }

    fn row_line(&self, row: &RowGridLine) -> Text {
        let RowGridLine::Row { label, cells, bold, .. } = row else {
            return Text::default();
        };
        let mut line = Text::plain(SPACE);
        line.append(&fit(label, LABEL_WIDTH), style_of(Role::Plain));
        line.append(SPACE, style_of(Role::Plain));
        let role = if *bold { Role::Heading } else { Role::Plain };
        for (_, text) in cells {
            line.append_cell(text, self.cell_width, style_of(role));
            line.append(SPACE, style_of(Role::Plain));
        }
        line
    }

    /// The column a row's cell at a place along it starts at, from 0.
    fn cell_left(&self, place: usize) -> usize {
        FIRST_CELL_LEFT + place * (self.cell_width + BAR_WIDTH)
    }

    /// The place along a row of the cell drawn at a column, from 0; none left of the first cell.
    pub fn place_at(&self, column: usize) -> Option<usize> {
        let along = column.checked_sub(self.cell_left(0))?;
        Some(along / (self.cell_width + BAR_WIDTH))
    }

    /// How many cells of a width a row has room for at a width of its own, at least one.
    pub fn cells_room(cell_width: usize, width: usize) -> usize {
        (width.saturating_sub(FIRST_CELL_LEFT) / (cell_width + BAR_WIDTH)).max(1)
    }

    /// The grid drawn at a width: its text with the roles of its runs; its frame and the lines between its cells; on
    /// each line of a gauge, the boxes its bars fill; and the cursor's outline around the selected cell.
    pub fn drawing(&self, width: usize) -> Drawing {
        let texts: Vec<Text> = self.lines.iter().map(|line| self.line(line, width)).collect();
        let mut drawing = Drawing::from_lines(&texts);
        self.add_frame(&mut drawing);
        for (line, grid_line) in (0..).zip(&self.lines) {
            drawing.primitives.extend(self.line_shapes(grid_line, line));
        }
        drawing.widen_to_shapes();
        drawing
    }

    /// The shapes of a line of the grid standing on a line of the drawing: a gauge's bars, or a row's cursor.
    fn line_shapes(&self, grid_line: &RowGridLine, line: u32) -> Vec<Primitive> {
        match grid_line {
            RowGridLine::Gauge(fills) => (0..)
                .zip(fills)
                .filter_map(|(place, fill)| {
                    bar_box(*fill, line, (self.cell_left(place), self.cell_width))
                })
                .collect(),
            RowGridLine::Row { cells, selected: Some(selected), .. } => {
                let place = cells.iter().position(|(step, _)| step == selected);
                let dots = |place| (self.cell_left(place) * DOTS_ACROSS as usize) as u32;
                let cell_dots = self.cell_width as u32 * DOTS_ACROSS;
                let down = self.cell_down(line);
                place
                    .map(|place| cell_outline((dots(place), dots(place) + cell_dots), down))
                    .into_iter()
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// The dots a cell on a line of the grid reaches down from and to: the rules over and under it, and where it has
    /// another line of the row there, the line's own edge.
    fn cell_down(&self, line: u32) -> (u32, u32) {
        let is_rule = |at: u32| matches!(self.lines.get(at as usize), Some(RowGridLine::Rule(_)));
        let over = line.checked_sub(1).filter(|over| is_rule(*over));
        let under = Some(line + 1).filter(|under| is_rule(*under));
        let top = over.map_or(line * DOTS_DOWN, line_middle);
        (top, under.map_or((line + 1) * DOTS_DOWN, line_middle))
    }

    /// The rules across the grid, and the frame's sides and the lines after the label and between the cells down
    /// from the top rule to the bottom one; the frame's left side is at the drawing's own edge, one edge with the
    /// text and the boxes over it.
    fn add_frame(&self, drawing: &mut Drawing) {
        let rules: Vec<(u32, RuledLineKind)> = (0..)
            .zip(&self.lines)
            .filter_map(|(line, grid_line)| match grid_line {
                RowGridLine::Rule(kind) => Some((line, *kind)),
                _ => None,
            })
            .collect();
        let inner = (0..=self.count).map(|place| column_middle(self.cell_left(place) - BAR_WIDTH));
        let bars: Vec<u32> = std::iter::once(0).chain(inner).collect();
        drawing.primitives.extend(ruled_frame(&rules, &bars));
    }
}

fn heading_line(text: &str, style: HeadingStyle, steps_text: &str, width: usize) -> Text {
    let style = style_of(style.role());
    if steps_text.is_empty() {
        return Text::styled(text, style);
    }
    let text_width = width.saturating_sub(cell_width(steps_text) + HEADING_GAP.len());
    let mut line = Text::styled(&fit(text, text_width), style);
    line.append(HEADING_GAP, style);
    line.append(steps_text, style_of(Role::Remark));
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    const VALUE: &str = "5";
    const STEPS_SHOWN: &str = "1-3 of 3";
    const CURSOR_STEP: usize = 1;
    const STEPS: usize = 3;
    const CELL_WIDTH: usize = 4;
    const WIDTH: usize = 40;
    const ROW_LINE: u32 = 2;
    const GAUGE_LINE: u32 = 3;

    fn grid() -> RowGrid {
        let (heading, label) = ("Offsets", "Note");
        let shown = |step: usize| if step == CURSOR_STEP { VALUE } else { "" };
        let cells = (0..STEPS).map(|step| (step, shown(step).to_string())).collect();
        RowGrid {
            lines: vec![
                RowGridLine::Heading {
                    text: heading.to_string(),
                    style: HeadingStyle::Dim,
                    steps_text: STEPS_SHOWN.to_string(),
                },
                RowGridLine::Rule(RuledLineKind::Top),
                RowGridLine::Row {
                    label: label.to_string(),
                    cells,
                    selected: Some(CURSOR_STEP),
                    bold: false,
                },
                RowGridLine::Gauge(vec![GaugeFill::Empty, GaugeFill::Full, GaugeFill::Half]),
                RowGridLine::Rule(RuledLineKind::Bottom),
            ],
            cell_width: CELL_WIDTH,
            count: STEPS,
        }
    }

    #[test]
    fn the_cursors_cell_and_the_steps_shown_are_where_they_belong() {
        let grid = grid();
        let drawing = grid.drawing(WIDTH);
        let [cursor] = drawing.boxes_of(Role::Cursor)[..] else { panic!("one outline") };
        let (left, cell) = (grid.cell_left(CURSOR_STEP), CELL_WIDTH as u32 * DOTS_ACROSS);
        let covered: String =
            drawing.lines[ROW_LINE as usize].chars().skip(left).take(CELL_WIDTH).collect();
        assert_eq!(covered.trim(), VALUE);
        let [over, under] = [ROW_LINE - 1, ROW_LINE + 1].map(line_middle);
        assert_eq!(cursor.top, over, "from the rule over the cell");
        assert_eq!(cursor.top + cursor.height, under - DOTS_DOWN / 2, "to the gauge under it");
        assert!(cursor.left < left as u32 * DOTS_ACROSS, "{cursor:?}");
        assert!(cursor.left + cursor.width > left as u32 * DOTS_ACROSS + cell, "{cursor:?}");
        let heading = &drawing.lines[0];
        assert!(heading.ends_with(STEPS_SHOWN), "{heading}");
        assert_eq!(heading.chars().count(), WIDTH);
    }

    #[test]
    fn the_frame_and_the_lines_between_cells_are_lines_and_no_text_draws_them() {
        let drawing = grid().drawing(WIDTH);
        assert!(!drawing.has_box_character(), "{:?}", drawing.lines);
        let frame = drawing.lines_of(Role::GridFrame);
        let (top_rule, bottom_rule, sides_and_rules) = (1, 4, 2);
        let (top, bottom) = (line_middle(top_rule), line_middle(bottom_rule));
        let sides = frame.iter().filter(|(from, to)| from.x == to.x).count();
        let rules = frame.iter().filter(|(from, to)| from.y == to.y).count();
        assert_eq!((sides, rules), (sides_and_rules, sides_and_rules));
        assert!(frame.iter().all(|(from, to)| from.y >= top && to.y <= bottom));
        assert_eq!(
            drawing.lines_of(Role::GridLine).len(),
            STEPS,
            "after the label and between cells"
        );
    }

    #[test]
    fn a_gauges_line_fills_a_box_for_each_bar_on_it() {
        let grid = grid();
        let bars = grid.drawing(WIDTH).boxes_of(Role::Gauge);
        let [full, half] = bars[..] else { panic!("two bars: {bars:?}") };
        let full_place = 1;
        assert_eq!(full.left, grid.cell_left(full_place) as u32 * DOTS_ACROSS);
        assert_eq!((full.top, full.height), (GAUGE_LINE * DOTS_DOWN, DOTS_DOWN));
        assert_eq!(half.height, DOTS_DOWN / 2, "a half fills the line's lower half");
    }
}
