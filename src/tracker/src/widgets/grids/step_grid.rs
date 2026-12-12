// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's rows view.

use crate::prelude::*;
use crate::widgets::geometry::{Size, WidgetArea};
use crate::widgets::grids::pattern_grid::{
    row_lines, rule_line, step_numbers_line, LabelKind, PatternGridWidths, RowLines, RuledLine,
    StepSpan,
};
use crate::widgets::map::Map;
use crate::widgets::Widget;

pub(crate) enum StepGridPart {
    Rule(RuledLine),
    StepNumbers,
    Row(RowLines),
}

/// `first` to `last` are the steps on screen.
pub(crate) struct StepGrid {
    pub(crate) parts: Vec<StepGridPart>,
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) beats: Vec<usize>,
    pub(crate) sounding: Option<usize>,
    pub(crate) widths: PatternGridWidths,
}

impl StepGrid {
    fn part_lines(&self, part: &StepGridPart) -> Vec<Text> {
        match part {
            StepGridPart::Rule(rule) => vec![rule_line(rule, self.widths)],
            StepGridPart::StepNumbers => {
                let span = StepSpan { first: self.first, last: self.last, beats: &self.beats };
                vec![step_numbers_line(span, self.sounding, self.widths)]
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

impl Widget for StepGrid {
    fn measure(&self, width: usize) -> Size {
        let height = self.parts.iter().map(|part| self.part_lines(part).len()).sum();
        Size { width, height }
    }

    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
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
    use crate::widgets::grids::pattern_grid::{LabelKind, RuledLineKind};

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
        let rule = RuledLine {
            kind: RuledLineKind::Top,
            first,
            last,
            beats: Vec::new(),
            boxed: None,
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
            beats: Vec::new(),
            sounding: None,
            widths: PatternGridWidths::with_label(label_width),
        }
    }

    #[test]
    fn the_grid_reports_where_the_cursors_cell_is_drawn() {
        let grid = grid_with_cursor();
        let width = 80;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        assert_eq!(grid.measure(width).height, lines.len());
        let cell = map.cursor().expect("the cursor's cell is reported");
        let line = lines[cell.top].text();
        let drawn: String = line.chars().skip(cell.left).take(cell.size.width).collect();
        assert_eq!(drawn.trim(), "7", "{line}");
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
            beats: Vec::new(),
            selected: None,
            blocked: Vec::new(),
        };
        let label_width = 16;
        let grid = StepGrid {
            parts: vec![StepGridPart::StepNumbers, StepGridPart::Row(row)],
            first,
            last,
            beats: Vec::new(),
            sounding: None,
            widths: PatternGridWidths::with_label(label_width),
        };
        let width = 80;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        let place = map.cursor().expect("the heading under the cursor is reported");
        assert!(lines[place.top].text().contains(heading), "{}", lines[place.top].text());
    }
}
