// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's piano roll.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;

use crate::boxes::{Arms, Weight};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::pattern_grid::{
    roll_row_line, rule_line, step_numbers_line, with_keyswitch_lights, with_read_head,
    with_read_head_across, PatternGridWidths, RollRow, RuledLine, StepSpan, CELL_WIDTH,
    MARK_COLUMN,
};
use crate::text::Text;

pub enum RollPart {
    Rule(RuledLine),
    StepNumbers,
    Pitch(RollRow),
}

/// `first` to `last` are the steps on screen.
pub struct RollGrid {
    pub parts: Vec<RollPart>,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub sounding: Option<usize>,
    pub keyswitched: Vec<usize>,
    pub label_width: usize,
}

/// Where on a note's cell a character of the roll is: on its body, or on its right edge (its last column or the divider
/// after it), which a note's length is dragged by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollGrip {
    Body,
    RightEdge,
}

/// The cell of the piano roll drawn under a character: its pitch, its step, and where on the cell the character is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollSpot {
    pub pitch: i64,
    pub step: usize,
    pub grip: RollGrip,
}

impl RollGrid {
    /// The cell drawn at a line of the grid, from its top, and a column, from its left; none on a rule, the step
    /// numbers or a label. The divider after a cell counts as that cell's right edge.
    pub fn cell_at(&self, line: usize, column: usize) -> Option<RollSpot> {
        let RollPart::Pitch(row) = self.parts.get(line)? else { return None };
        let spans = |step: &usize| {
            self.cell_column(*step).is_some_and(|left| (left..=left + CELL_WIDTH).contains(&column))
        };
        let step = (self.first..self.last).find(spans)?;
        let last_column = self.cell_column(step)? + CELL_WIDTH - 1;
        let grip = if column >= last_column { RollGrip::RightEdge } else { RollGrip::Body };
        Some(RollSpot { pitch: row.pitch, step, grip })
    }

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
        match self.read_head_column() {
            Some(column) => with_read_head(line, column),
            None => line,
        }
    }

    /// The column of the read head's bar, where a step sounds on screen.
    fn read_head_column(&self) -> Option<usize> {
        self.sounding.and_then(|step| self.mark_column(step))
    }

    /// A rule as the read head's bar crosses it, joined to the bar in the pitch row above it and the one below.
    fn rule_crossed(&self, line: Text, place: usize) -> Text {
        let Some(column) = self.read_head_column() else {
            return line;
        };
        let is_pitch = |at: Option<usize>| {
            matches!(at.and_then(|at| self.parts.get(at)), Some(RollPart::Pitch(_)))
        };
        let bar = |reaches: bool| if reaches { Weight::Light } else { Weight::None };
        let up = bar(is_pitch(place.checked_sub(1)));
        let down = bar(is_pitch(Some(place + 1)));
        with_read_head_across(line, column, Arms { up, down, ..Arms::default() })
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

impl RollGrid {
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut lights_drawn = self.keyswitched.is_empty();
        for (place, part) in self.parts.iter().enumerate() {
            let mut line = self.part_line(part);
            if let RollPart::Rule(_) = part {
                line = self.rule_crossed(line, place);
            }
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

    use llamatron_strings::marks;

    use super::*;
    use crate::boxes::arms_of;
    use crate::pattern_grid::{CellEdge, CellKind, LabelKind, RollCell, RuledLineKind};

    fn roll_with_cursor() -> RollGrid {
        let (first, last) = (0, 4);
        let cursor_step = 1;
        let rule = |kind: RuledLineKind| {
            RollPart::Rule(RuledLine {
                kind,
                first,
                last,
                beats: BeatSteps::default(),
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
            pitch: 0,
            label: "C4".to_string(),
            label_kind: LabelKind::Plain,
            steps,
            beats: BeatSteps::default(),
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
            beats: BeatSteps::default(),
            sounding: None,
            keyswitched: vec![first],
            label_width,
        }
    }

    /// The bar a sounding step draws down the pitch rows joins every rule it meets: the heading above the first row
    /// and the bottom below the last, each drawn by the junction of its line and the bar.
    #[test]
    fn the_read_head_joins_the_rules_it_crosses() {
        let mut grid = roll_with_cursor();
        let sounding = 2;
        grid.sounding = Some(sounding);
        let lines = grid.draw(&mut Map::default());
        let column = grid.mark_column(sounding).expect("the sounding step on screen");
        let arms_at = |line: usize| {
            let character = lines[line].char_at(column).map(String::from).unwrap_or_default();
            arms_of(&character).unwrap_or_default()
        };
        let (heading, pitch, bottom) = (2, 3, 4);
        assert_eq!(lines[pitch].char_at(column), marks::MSG_READ_HEAD.chars().next());
        assert!(arms_at(heading).down != Weight::None && arms_at(heading).up == Weight::None);
        assert!(arms_at(bottom).up != Weight::None && arms_at(bottom).down == Weight::None);
    }

    #[test]
    fn the_roll_lights_keyswitches_and_reports_the_cursors_cell() {
        let grid = roll_with_cursor();
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let pitch_line = 3;
        let light = marks::MSG_KEYSWITCH_LIGHT.chars().next();
        let lit_column = grid.mark_column(grid.first);
        assert_eq!(lit_column.and_then(|column| lines[pitch_line].char_at(column)), light);
        let cell = map.cursor().expect("the cursor's cell is reported");
        assert_eq!(cell.top, pitch_line);
        assert_eq!(Some(cell.left), grid.cell_column(1));
    }
}
