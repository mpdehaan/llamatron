// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's piano roll.

use crate::prelude::*;
use crate::widgets::geometry::{Size, WidgetArea};
use crate::widgets::grids::pattern_grid::{
    roll_row_line, rule_line, step_numbers_line, with_keyswitch_lights, with_read_head,
    PatternGridWidths, RollRow, RuledLine, StepSpan, CELL_WIDTH, MARK_COLUMN,
};
use crate::widgets::map::Map;
use crate::widgets::Widget;

pub(crate) enum RollPart {
    Rule(RuledLine),
    StepNumbers,
    Pitch(RollRow),
}

/// `first` to `last` are the steps on screen.
pub(crate) struct RollGrid {
    pub(crate) parts: Vec<RollPart>,
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) beats: Vec<usize>,
    pub(crate) sounding: Option<usize>,
    pub(crate) keyswitched: Vec<usize>,
    pub(crate) label_width: usize,
}

impl RollGrid {
    fn cell_column(&self, step: usize) -> Option<usize> {
        if !(self.first..self.last).contains(&step) {
            return None;
        }
        PatternGridWidths::with_label(self.label_width).cell_column(self.first, step)
    }

    fn mark_column(&self, step: usize) -> Option<usize> {
        Some(self.cell_column(step)? + MARK_COLUMN)
    }

    fn pitch_line(&self, row: &RollRow) -> Text {
        let line = roll_row_line(row, self.label_width);
        let read_head = self.sounding.and_then(|step| self.mark_column(step));
        match read_head {
            Some(column) => with_read_head(vec![line], column).remove(0),
            None => line,
        }
    }

    fn part_line(&self, part: &RollPart) -> Text {
        match part {
            RollPart::Rule(rule) => {
                rule_line(rule, PatternGridWidths::with_label(self.label_width))
            }
            RollPart::StepNumbers => {
                let span = StepSpan { first: self.first, last: self.last, beats: &self.beats };
                step_numbers_line(
                    span,
                    self.sounding,
                    PatternGridWidths::with_label(self.label_width),
                )
            }
            RollPart::Pitch(row) => self.pitch_line(row),
        }
    }

    fn cursor_cell(&self, row: &RollRow, top: usize) -> Option<WidgetArea> {
        let (step, _, _) = row.steps.iter().find(|(_, _, cell)| cell.selected)?;
        Some(WidgetArea {
            left: self.cell_column(*step)?,
            top,
            size: Size { width: CELL_WIDTH, height: 1 },
        })
    }

    fn add_lights(&self, line: &Text) -> Text {
        let columns: Vec<usize> =
            self.keyswitched.iter().filter_map(|step| self.mark_column(*step)).collect();
        with_keyswitch_lights(line, &columns)
    }
}

impl Widget for RollGrid {
    fn measure(&self, width: usize) -> Size {
        Size { width, height: self.parts.len() }
    }

    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut lights_drawn = self.keyswitched.is_empty();
        for part in &self.parts {
            let mut line = self.part_line(part);
            if let RollPart::Pitch(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.mark_cursor(area);
                }
                if !lights_drawn {
                    line = self.add_lights(&line);
                    lights_drawn = true;
                }
            }
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::widgets::grids::pattern_grid::{
        CellEdge, CellKind, LabelKind, RollCell, RuledLineKind,
    };

    fn roll_with_cursor() -> RollGrid {
        let (first, last) = (0, 4);
        let cursor_step = 1;
        let rule = |kind: RuledLineKind| {
            RollPart::Rule(RuledLine {
                kind,
                first,
                last,
                beats: Vec::new(),
                boxed: None,
                joints: true,
            })
        };
        let steps = (first..last)
            .map(|step| {
                let cell = RollCell::of(CellKind::Empty, step == cursor_step);
                (step, CellEdge::Divider, cell)
            })
            .collect();
        let pitch = RollRow {
            label: "C4".to_string(),
            label_kind: LabelKind::Plain,
            steps,
            beats: Vec::new(),
            last_edge: CellEdge::Divider,
        };
        let label_width = 8;
        RollGrid {
            parts: vec![
                rule(RuledLineKind::Top),
                RollPart::StepNumbers,
                rule(RuledLineKind::Heading),
                RollPart::Pitch(pitch),
                rule(RuledLineKind::Bottom),
            ],
            first,
            last,
            beats: Vec::new(),
            sounding: None,
            keyswitched: vec![first],
            label_width,
        }
    }

    #[test]
    fn the_roll_lights_keyswitches_and_reports_the_cursors_cell() {
        let grid = roll_with_cursor();
        let width = 80;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        assert_eq!(grid.measure(width).height, lines.len());
        let pitch_line = 3;
        let light = marks::MSG_KEYSWITCH_LIGHT.chars().next();
        let lit_column = grid.mark_column(grid.first);
        assert_eq!(lit_column.and_then(|column| lines[pitch_line].char_at(column)), light);
        let cell = map.cursor().expect("the cursor's cell is reported");
        assert_eq!(cell.top, pitch_line);
        assert_eq!(Some(cell.left), grid.cell_column(1));
    }
}
