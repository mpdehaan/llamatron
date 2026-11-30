// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The step grid widget: the pattern editor's rows view as a grid of steps, its rules, the line of step numbers with
//! the sounding step lit, and each row's cells, the cursor's cell reversed and reported in the map. The rows view says
//! what each part holds, and the grid draws it.

use crate::forms::pattern_grid::{
    row_lines, rule_line, step_numbers_line, RowLines, Rule, StepSpan, CELL_WIDTH, EDGE_WIDTH,
};
use crate::text::Text;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// The id the cursor's cell is reported by in the map.
pub const CURSOR_CELL: usize = 0;

/// One part of the grid, top to bottom: a rule across it, the line of step numbers, or a row's lines.
pub enum GridPart {
    Rule(Rule),
    StepNumbers,
    Row(RowLines),
}

/// The step grid: its parts in order, the steps on screen, those that start a beat, the step that sounds, and the
/// label column's width.
pub struct StepGrid {
    pub parts: Vec<GridPart>,
    pub first: usize,
    pub last: usize,
    pub beats: Vec<usize>,
    pub sounding: Option<usize>,
    pub label_width: usize,
}

impl StepGrid {
    /// A part's lines.
    fn part_lines(&self, part: &GridPart) -> Vec<Text> {
        match part {
            GridPart::Rule(rule) => vec![rule_line(rule, self.label_width)],
            GridPart::StepNumbers => {
                let span = StepSpan {
                    first: self.first,
                    last: self.last,
                    beats: &self.beats,
                };
                vec![step_numbers_line(span, self.sounding, self.label_width)]
            }
            GridPart::Row(row) => row_lines(row, self.label_width),
        }
    }

    /// Where the cursor's cell stands, in a row drawn from a line down, where the row holds the cursor: past the grid's
    /// left edge, the labels, and each step before it with its edge, then its own edge.
    fn cursor_cell(&self, row: &RowLines, top: usize) -> Option<Area> {
        let (step, line) = row.selected?;
        let steps_before = step.checked_sub(self.first)?;
        let before_steps = EDGE_WIDTH + self.label_width;
        Some(Area {
            left: before_steps + steps_before * (CELL_WIDTH + EDGE_WIDTH) + EDGE_WIDTH,
            top: top + line,
            size: Size {
                width: CELL_WIDTH,
                height: 1,
            },
        })
    }
}

impl Widget for StepGrid {
    fn measure(&self, width: usize) -> Size {
        let height = self
            .parts
            .iter()
            .map(|part| self.part_lines(part).len())
            .sum();
        Size { width, height }
    }

    /// Each part's lines in order, the cursor's cell reported where a row holds it.
    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for part in &self.parts {
            if let GridPart::Row(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.add(CURSOR_CELL, area);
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
    use crate::forms::pattern_grid::{LabelKind, RuleKind};

    /// A rule over a made-up row of four steps, the cursor on step 3's cell holding 7.
    fn grid_with_cursor() -> StepGrid {
        let (first, last, steps) = (0, 4, 4);
        let cursor_step = 2;
        let value = "7";
        let cells = (0..steps)
            .map(|step| {
                let shown = if step == cursor_step { value } else { "" };
                vec![shown.to_string()]
            })
            .collect();
        let row = RowLines {
            labels: vec!["Degree".to_string()],
            label_kinds: vec![LabelKind::Bold],
            heading: false,
            cells,
            first,
            last,
            beats: Vec::new(),
            selected: Some((cursor_step, 0)),
            blocked: Vec::new(),
        };
        let rule = Rule {
            kind: RuleKind::Top,
            first,
            last,
            beats: Vec::new(),
            boxed: None,
            joints: true,
        };
        let label_width = 10;
        StepGrid {
            parts: vec![
                GridPart::Rule(rule),
                GridPart::StepNumbers,
                GridPart::Row(row),
            ],
            first,
            last,
            beats: Vec::new(),
            sounding: None,
            label_width,
        }
    }

    /// The grid draws as many lines as it measures, and the cursor's cell it reports is where its value is drawn.
    #[test]
    fn the_grid_reports_where_the_cursors_cell_is_drawn() {
        let grid = grid_with_cursor();
        let width = 80;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        assert_eq!(grid.measure(width).height, lines.len());
        let cell = map
            .area_of(CURSOR_CELL)
            .expect("the cursor's cell is reported");
        let line = lines[cell.top].text();
        let drawn: String = line.chars().skip(cell.left).take(cell.size.width).collect();
        assert_eq!(drawn.trim(), "7", "{line}");
    }
}
