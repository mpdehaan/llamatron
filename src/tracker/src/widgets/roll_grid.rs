// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The roll grid widget: the pattern editor's piano roll as a grid of steps across and pitches down, its rules, the line
//! of step numbers, each pitch's row of cells, the read head down the sounding step, a light over each keyswitched step,
//! and the cursor's cell reported in the map. The pattern editor says what each part holds, and the grid draws it.

use crate::forms::pattern_grid::{
    roll_row_line, rule_line, step_numbers_line, with_keyswitch_lights, with_read_head, RollRow,
    Rule, StepSpan, CELL_WIDTH, EDGE_WIDTH, MARK_COLUMN,
};
use crate::text::Text;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// The id the cursor's cell is reported by in the map.
pub const CURSOR_CELL: usize = 0;

/// One part of the roll, top to bottom: a rule across it, the line of step numbers, or a pitch's row.
pub enum RollPart {
    Rule(Rule),
    StepNumbers,
    Pitch(RollRow),
}

/// The roll grid: its parts in order, the steps on screen, those that start a beat, the step that sounds, the steps
/// that switch keys, and the label column's width.
pub struct RollGrid {
    pub parts: Vec<RollPart>,
    pub first: usize,
    pub last: usize,
    pub beats: Vec<usize>,
    pub sounding: Option<usize>,
    pub keyswitched: Vec<usize>,
    pub label_width: usize,
}

impl RollGrid {
    /// Where a step's cell starts: past the grid's left edge, the labels, and each step before it with its edge, then
    /// its own edge; None for a step off screen.
    fn cell_column(&self, step: usize) -> Option<usize> {
        if !(self.first..self.last).contains(&step) {
            return None;
        }
        let before_steps = EDGE_WIDTH + self.label_width;
        Some(before_steps + (step - self.first) * (CELL_WIDTH + EDGE_WIDTH) + EDGE_WIDTH)
    }

    /// The column of a step's mark, the middle of its cell.
    fn mark_column(&self, step: usize) -> Option<usize> {
        Some(self.cell_column(step)? + MARK_COLUMN)
    }

    /// A pitch's row drawn, with the read head down the sounding step where no note's bar stands.
    fn pitch_line(&self, row: &RollRow) -> Text {
        let line = roll_row_line(row, self.label_width);
        let head = self.sounding.and_then(|step| self.mark_column(step));
        match head {
            Some(column) => with_read_head(vec![line], column).remove(0),
            None => line,
        }
    }

    /// A part's line: a rule, the step numbers, the sounding step's lit, or a pitch's row.
    fn part_line(&self, part: &RollPart) -> Text {
        match part {
            RollPart::Rule(rule) => rule_line(rule, self.label_width),
            RollPart::StepNumbers => {
                let span = StepSpan {
                    first: self.first,
                    last: self.last,
                    beats: &self.beats,
                };
                step_numbers_line(span, self.sounding, self.label_width)
            }
            RollPart::Pitch(row) => self.pitch_line(row),
        }
    }

    /// Where the cursor's cell stands in a pitch's row drawn on a line, where the row holds it.
    fn cursor_cell(&self, row: &RollRow, top: usize) -> Option<Area> {
        let (step, _, _) = row.steps.iter().find(|(_, _, cell)| cell.selected)?;
        Some(Area {
            left: self.cell_column(*step)?,
            top,
            size: Size {
                width: CELL_WIDTH,
                height: 1,
            },
        })
    }

    /// The top pitch's line with a light over each keyswitched step's cell.
    fn lit(&self, line: &Text) -> Text {
        let columns: Vec<usize> = self
            .keyswitched
            .iter()
            .filter_map(|step| self.mark_column(*step))
            .collect();
        with_keyswitch_lights(line, &columns)
    }
}

impl Widget for RollGrid {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.parts.len(),
        }
    }

    /// Each part's line in order, the top pitch's lit over its keyswitched steps, the cursor's cell reported.
    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut lit = self.keyswitched.is_empty();
        for part in &self.parts {
            let mut line = self.part_line(part);
            if let RollPart::Pitch(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.add(CURSOR_CELL, area);
                }
                if !lit {
                    line = self.lit(&line);
                    lit = true;
                }
            }
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use llamatron_strings::marks;

    use super::*;
    use crate::forms::pattern_grid::{CellKind, Edge, LabelKind, RollCell, RuleKind};

    /// A made-up roll of four steps and one pitch under its rules, the cursor on step 2 of the pitch, step 1
    /// switching keys.
    fn roll_with_cursor() -> RollGrid {
        let (first, last) = (0, 4);
        let cursor_step = 1;
        let rule = |kind: RuleKind| {
            RollPart::Rule(Rule {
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
                (step, Edge::Divider, cell)
            })
            .collect();
        let pitch = RollRow {
            label: "C4".to_string(),
            label_kind: LabelKind::Plain,
            steps,
            beats: Vec::new(),
            last_edge: Edge::Divider,
        };
        let label_width = 8;
        RollGrid {
            parts: vec![
                rule(RuleKind::Top),
                RollPart::StepNumbers,
                rule(RuleKind::Heading),
                RollPart::Pitch(pitch),
                rule(RuleKind::Bottom),
            ],
            first,
            last,
            beats: Vec::new(),
            sounding: None,
            keyswitched: vec![first],
            label_width,
        }
    }

    /// The roll draws a line for each part, lights the keyswitched step over the top pitch, and reports the cursor's
    /// cell on its pitch's line.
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
        assert_eq!(
            lit_column.and_then(|column| lines[pitch_line].char_at(column)),
            light
        );
        let cell = map
            .area_of(CURSOR_CELL)
            .expect("the cursor's cell is reported");
        assert_eq!(cell.top, pitch_line);
        assert_eq!(Some(cell.left), grid.cell_column(1));
    }
}
