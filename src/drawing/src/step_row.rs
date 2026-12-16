// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of steps a setting is edited as on a page of its own, as every front end draws it: the remark saying what a
//! step does and the line saying what the cursor's step plays, then the steps' numbers over the row, the cursor's step
//! drawn reversed; a row of switches as a line of them, a row of numbers as a vertical gauge rising or falling from its
//! zero line over the line of the numbers, a guitar's bar as its strokes' marks over their accents.

use llamatron_model::objects::generators::accompaniment;
use llamatron_model::pages::own_editors::{HeldSteps, OwnEditor};
use llamatron_strings::{labels, marks};

use crate::frame::FrameEdge;
use crate::map::Map;
use crate::pattern_grid::CELL_WIDTH;
use crate::row_grid::{HeadingStyle, RowGrid, RowGridLine};
use crate::text::Text;
use crate::vertical_gauge::{gauge_cell, Resolution};

/// The width the row is drawn at: any, since every step is shown and its remark names no steps out of sight.
const ANY_WIDTH: usize = 0;

/// The line of the drawing the steps' numbers stand on: under the remark, a blank line and the top rule.
const NUMBERS_LINE: usize = 3;
/// The first line under the steps' numbers and the rule between: a row of switches' line, a gauge's top level.
const FIRST_STEP_LINE: usize = NUMBERS_LINE + 2;
/// How far from the drawing's end the row's own line stands: over the bottom rule.
const OWN_LINE_FROM_END: usize = 2;
/// How many lines a gauge has each way from its zero line, a level a line.
pub const GAUGE_LEVELS: i64 = 7;
/// The line a gauge's zero line, the rule between its levels above and below zero, stands on.
const ZERO_LINE: usize = FIRST_STEP_LINE + GAUGE_LEVELS as usize;

/// A row of steps as the setting holds them, its cursor on a step.
pub struct StepRowDrawing<'a> {
    pub editor: &'a OwnEditor,
    pub held: &'a HeldSteps,
    pub step: usize,
}

impl StepRowDrawing<'_> {
    /// The drawing's lines.
    pub fn lines(&self) -> Vec<Text> {
        self.grid().draw(ANY_WIDTH, &mut Map::default())
    }

    /// The step whose cell is drawn at a character of the drawing, by its line and column from 0, on any line from the
    /// steps' numbers down to the row's last; none off the row's cells.
    pub fn step_on_cell(&self, line: usize, column: usize) -> Option<usize> {
        let last_line = self.grid().lines.len().checked_sub(OWN_LINE_FROM_END)?;
        let step =
            self.grid().place_at(column).filter(|_| (NUMBERS_LINE..=last_line).contains(&line))?;
        (step < self.held.count()).then_some(step)
    }

    /// The level of a gauge drawn on a line, its zero line 0; none on any other line, or on a row of switches.
    pub fn level_on_line(&self, line: usize) -> Option<i64> {
        let level = self.level_toward(line)?;
        let is_on_gauge = (FIRST_STEP_LINE..=ZERO_LINE + GAUGE_LEVELS as usize).contains(&line);
        is_on_gauge.then_some(level)
    }

    /// The level of a gauge a line stands at, a line above its top standing at the top and one below its bottom at
    /// the bottom, as a drag past either end holds there; none on a row of switches.
    pub fn level_toward(&self, line: usize) -> Option<i64> {
        let HeldSteps::Numbers(_) = self.held else { return None };
        let from_zero = ZERO_LINE as i64 - i64::try_from(line).ok()?;
        Some(from_zero.clamp(-GAUGE_LEVELS, GAUGE_LEVELS))
    }

    /// The row's grid: the remark, the cursor's step's note or a blank line, the steps' numbers, the row's lines, and
    /// the rules around them.
    fn grid(&self) -> RowGrid {
        let count = self.held.count();
        let note = self.editor.step_note(self.held, self.step).unwrap_or_default();
        let mut lines = vec![
            RowGridLine::Heading {
                text: self.editor.remark(self.held),
                style: HeadingStyle::Dim,
                steps_text: String::new(),
            },
            RowGridLine::Drawn(Text::plain(&note)),
            RowGridLine::Rule { edge: FrameEdge::Top, count },
            self.row(StepLine::Numbers, |step| (step + 1).to_string()),
            RowGridLine::Rule { edge: FrameEdge::Between, count },
        ];
        match self.held {
            HeldSteps::Switches(switches) => {
                lines.push(self.row(StepLine::Own, |step| switch_text(switches[step])));
            }
            HeldSteps::Numbers(numbers) => lines.extend(self.gauge(numbers)),
            HeldSteps::Bar(bar) => {
                let strokes = &bar.strokes;
                lines.push(self.row(StepLine::Own, |step| strokes[step].stroke.mark().to_string()));
                lines.push(
                    self.row(StepLine::Accent, |step| switch_text(strokes[step].is_accented)),
                );
            }
        }
        lines.push(RowGridLine::Rule { edge: FrameEdge::Bottom, count });
        RowGrid { lines, cell_width: CELL_WIDTH }
    }

    /// A gauge's lines: its levels above zero, its zero line, its levels below zero, then the line of its numbers, the
    /// row's label beside them.
    fn gauge(&self, numbers: &[Option<i64>]) -> Vec<RowGridLine> {
        let level_line = |level: i64| {
            let cell = |step: usize| {
                numbers[step].map_or("", |number| gauge_cell(number, level, Resolution::Whole))
            };
            self.row(StepLine::Level, |step| cell(step).to_string())
        };
        let count = numbers.len();
        let mut lines: Vec<RowGridLine> = (1..=GAUGE_LEVELS).rev().map(level_line).collect();
        lines.push(RowGridLine::Rule { edge: FrameEdge::Between, count });
        lines.extend((1..=GAUGE_LEVELS).map(|level| level_line(-level)));
        lines.push(self.row(StepLine::Own, |step| number_text(numbers[step])));
        lines
    }

    /// A line of the row's steps, each cell's text by its step: the steps' numbers, bold under their label; a level of a
    /// gauge, unlabeled; or the row's own line under its label, the cursor's step reversed.
    fn row(&self, line: StepLine, text: impl Fn(usize) -> String) -> RowGridLine {
        let (label, selected) = match line {
            StepLine::Numbers => (labels::MSG_STEP_NUMBER_ROW_LABEL, None),
            StepLine::Level => ("", None),
            StepLine::Own => (self.editor.label, Some(self.step)),
            StepLine::Accent => (accompaniment::MSG_ACCENT_ROW_LABEL, None),
        };
        RowGridLine::Row {
            label: label.to_string(),
            cells: (0..self.held.count()).map(|step| (step, text(step))).collect(),
            selected,
            bold: line == StepLine::Numbers,
        }
    }
}

/// A line of a row's steps: the steps' numbers, a level of a gauge, the row's own line, or a bar's accents under its
/// strokes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StepLine {
    Numbers,
    Level,
    Own,
    Accent,
}

/// A switch's mark, on or off.
fn switch_text(is_on: bool) -> String {
    if is_on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }.to_string()
}

/// A step's number, blank for none, marked where it stands past the gauge's top or bottom.
fn number_text(number: Option<i64>) -> String {
    let Some(number) = number else { return String::new() };
    let past = match number {
        _ if number > GAUGE_LEVELS => marks::MSG_OVER_THE_TOP_MARK,
        _ if number < -GAUGE_LEVELS => marks::MSG_UNDER_THE_BOTTOM_MARK,
        _ => "",
    };
    format!("{number}{past}")
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::generators::arp::OFFSETS;
    use llamatron_model::objects::generators::timing::RUSH_STEPS;

    use super::*;

    fn editor(setting: llamatron_core::editing::setting::SettingId) -> &'static OwnEditor {
        OwnEditor::of(setting).expect("an editor")
    }

    #[test]
    fn a_click_on_a_switch_finds_its_step_and_nothing_off_the_row() {
        let held = HeldSteps::Switches(vec![false, true, false]);
        let drawing = StepRowDrawing { editor: editor(RUSH_STEPS.id()), held: &held, step: 0 };
        let lines = drawing.lines();
        let on = lines[FIRST_STEP_LINE].text().find(marks::MSG_TOGGLE_ON).expect("a switch on");
        let column = lines[FIRST_STEP_LINE].text()[..on].chars().count();
        assert_eq!(drawing.step_on_cell(FIRST_STEP_LINE, column), Some(1));
        assert_eq!(drawing.step_on_cell(FIRST_STEP_LINE, 0), None, "the label");
        assert_eq!(drawing.level_on_line(FIRST_STEP_LINE), None, "switches have no levels");
    }

    #[test]
    fn a_gauge_rises_to_its_number_and_tells_each_lines_level() {
        let number = 2;
        let held = HeldSteps::Numbers(vec![Some(number), None]);
        let drawing = StepRowDrawing { editor: editor(OFFSETS.id()), held: &held, step: 0 };
        let lines = drawing.lines();
        let top_lit = ZERO_LINE - number as usize;
        assert!(lines[top_lit].text().contains(marks::MSG_GAUGE_BAR), "lit up to its number");
        assert!(!lines[top_lit - 1].text().contains(marks::MSG_GAUGE_BAR), "dark above it");
        assert_eq!(drawing.level_on_line(top_lit), Some(number));
        assert_eq!(drawing.level_on_line(ZERO_LINE), Some(0));
        assert_eq!(drawing.level_on_line(NUMBERS_LINE), None, "the numbers are no level");
        assert_eq!(
            drawing.level_toward(NUMBERS_LINE),
            Some(GAUGE_LEVELS),
            "above holds at the top"
        );
        assert_eq!(drawing.level_toward(lines.len()), Some(-GAUGE_LEVELS), "below at the bottom");
        let numbers = lines[NUMBERS_LINE].text();
        let second = numbers.find(" 2 ").expect("the second step's number");
        let column = numbers[..=second].chars().count();
        assert_eq!(drawing.step_on_cell(top_lit, column), Some(1));
    }
}
