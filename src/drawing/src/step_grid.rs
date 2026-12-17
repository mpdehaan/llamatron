// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's rows view.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;

use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::pattern_grid::{
    row_lines, rule_line, step_numbers_line, EdgeDrawing, LabelKind, PatternGridWidths, RowLines,
    RuledLine, StepSpan,
};
use crate::text::Text;

pub enum StepGridPart {
    Rule(RuledLine),
    StepNumbers,
    Row(RowLines),
}

impl StepGridPart {
    /// The lines the part is drawn on.
    fn height(&self) -> usize {
        match self {
            StepGridPart::Rule(_) | StepGridPart::StepNumbers => 1,
            StepGridPart::Row(row) => row.labels.len(),
        }
    }

    fn is_heading(&self) -> bool {
        matches!(self, StepGridPart::Row(row) if row.heading)
    }
}

/// `first` to `last` are the steps on screen.
pub struct StepGrid {
    pub parts: Vec<StepGridPart>,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub sounding: Option<usize>,
    pub widths: PatternGridWidths,
}

impl StepGrid {
    /// Draw the rule closing the grid with no joints, as under a section's heading whose rows are not shown.
    pub fn hide_bottom_joints(&mut self) {
        if let Some(StepGridPart::Rule(rule)) = self.parts.last_mut() {
            rule.joints = false;
        }
    }

    /// The lines the grid draws its section headings on, from its top.
    pub fn heading_lines(&self) -> Vec<usize> {
        let mut found = Vec::new();
        let mut line = 0;
        for part in &self.parts {
            if part.is_heading() {
                found.push(line);
            }
            line += part.height();
        }
        found
    }

    /// The row and step of the cell drawn at a line of the grid, from its top, and a column, from its left: the row
    /// counted among the grid's rows, from its first; none on a rule, a heading, a label or an edge.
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

    /// The grid's rows from its first, each with the line its first line is drawn on.
    fn rows(&self) -> impl Iterator<Item = (usize, &RowLines)> {
        let parts = self.parts.iter().scan(0, |top, part| {
            let at = *top;
            *top += part.height();
            Some((at, part))
        });
        parts.filter_map(|(top, part)| match part {
            StepGridPart::Row(row) => Some((top, row)),
            _ => None,
        })
    }

    /// Whether a step's cell is drawn across a column.
    fn is_cell_at(&self, step: usize, column: usize) -> bool {
        let left = self.widths.cell_column(self.first, step);
        left.is_some_and(|left| (left..left + self.widths.cell).contains(&column))
    }

    fn part_lines(&self, part: &StepGridPart) -> Vec<Text> {
        match part {
            StepGridPart::Rule(rule) => vec![rule_line(rule, self.widths)],
            StepGridPart::StepNumbers => {
                let span = StepSpan { first: self.first, last: self.last, beats: &self.beats };
                let edges = EdgeDrawing::Characters;
                vec![step_numbers_line(span, self.sounding, self.widths, edges)]
            }
            StepGridPart::Row(row) => row_lines(row, self.widths),
        }
    }

    fn cursor_cell(&self, row: &RowLines, top: usize) -> Option<WidgetArea> {
        if row.heading {
            return self.cursor_heading(row, top);
        }
        let (step, line) = row.selected?;
        Some(WidgetArea {
            left: self.widths.cell_column(self.first, step)?,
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
    use crate::pattern_grid::{LabelKind, RuledLineKind};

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
            beats: BeatSteps::default(),
            selected: Some((cursor_step, 0)),
            blocked: Vec::new(),
            inherited: Vec::new(),
        };
        let rule = RuledLine {
            kind: RuledLineKind::Top,
            first,
            last,
            beats: BeatSteps::default(),
            joints: true,
        };
        let label_width = 10;
        StepGrid {
            parts: vec![
                StepGridPart::Rule(rule),
                StepGridPart::StepNumbers,
                StepGridPart::Row(row),
            ],
            first,
            last,
            beats: BeatSteps::default(),
            sounding: None,
            widths: PatternGridWidths::with_label(label_width),
        }
    }

    #[test]
    fn the_grid_reports_where_the_cursors_cell_is_drawn() {
        let grid = grid_with_cursor();
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let drawn = map.cursor_text(&lines);
        assert_eq!(drawn.trim(), "7", "{drawn}");
    }

    #[test]
    fn the_grid_reports_a_section_heading_under_the_cursor_as_the_cursors_place() {
        let (first, last) = (0, 4);
        let heading = "- Advanced";
        let row = RowLines {
            labels: vec![heading.to_string()],
            label_kinds: vec![LabelKind::Reversed],
            heading: true,
            cells: Vec::new(),
            first,
            last,
            beats: BeatSteps::default(),
            selected: None,
            blocked: Vec::new(),
            inherited: Vec::new(),
        };
        let label_width = 16;
        let grid = StepGrid {
            parts: vec![StepGridPart::StepNumbers, StepGridPart::Row(row)],
            first,
            last,
            beats: BeatSteps::default(),
            sounding: None,
            widths: PatternGridWidths::with_label(label_width),
        };
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let place = map.cursor().expect("the heading under the cursor is reported");
        assert!(lines[place.top].text().contains(heading), "{}", lines[place.top].text());
    }
}
