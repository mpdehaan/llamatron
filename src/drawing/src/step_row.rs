// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of steps a setting is edited as on a page of its own, as every front end draws it at a width: the remarks
//! saying what a step does, wrapped to the width, why the row cannot be changed where it is locked, and the line saying
//! what the cursor's step plays with which steps show where not all fit; then the steps' numbers over the row, as many
//! as fit, those around the cursor's step, the cursor's step outlined; a row of switches as a line of them, a row
//! of numbers as a vertical gauge rising or falling from its zero line over the line of the numbers, numbers never
//! blank and a draw's slots as a line of them, a guitar's bar as its strokes' marks over their accents.

use llamatron_model::objects::generators::accompaniment;
use llamatron_model::pages::own_editors::{HeldSteps, OwnEditor};
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named};

use crate::drawn::{Drawing, LineKind};
use crate::pattern_grid::{RuledLineKind, CELL_WIDTH};
use crate::row_grid::{HeadingStyle, RowGrid, RowGridLine, VisibleRowSteps};
use crate::text::Text;
use crate::vertical_gauge::{gauge_fill, GaugeFill};
use crate::wrapped;

/// How many lines below the remarks the steps' numbers stand: under the line about the cursor's step and the top rule.
const NUMBERS_FROM_REMARKS: usize = 2;
/// How many lines below the steps' numbers the row's first line stands: under the rule between.
const STEPS_FROM_NUMBERS: usize = 2;
/// How far from the drawing's end the row's own line stands: over the bottom rule.
const OWN_LINE_FROM_END: usize = 2;
/// How many lines a gauge has each way from its zero line, a level a line.
pub const GAUGE_LEVELS: i64 = 7;

/// A row of steps as the setting stores them, its cursor on a step, drawn at a width; the reason it cannot be changed
/// where it is locked.
pub struct StepRowDrawing<'a> {
    pub editor: &'a OwnEditor,
    pub held: &'a HeldSteps,
    pub step: usize,
    pub lock: Option<&'a str>,
    pub width: usize,
}

impl StepRowDrawing<'_> {
    /// The row drawn at its width.
    pub fn drawing(&self) -> Drawing {
        Drawing { line_kind: LineKind::EditedRow, ..self.grid().drawing(self.width) }
    }

    /// The step whose cell is drawn at a character of the drawing, by its line and column from 0, on any line from the
    /// steps' numbers down to the row's last; none off the row's cells.
    pub fn step_on_cell(&self, line: usize, column: usize) -> Option<usize> {
        let grid = self.grid();
        let last_line = grid.lines.len().checked_sub(OWN_LINE_FROM_END)?;
        let is_on_row = (self.numbers_line()..=last_line).contains(&line);
        let step = self.window().first + grid.place_at(column).filter(|_| is_on_row)?;
        (step < self.window().last).then_some(step)
    }

    /// The level of a gauge drawn on a line, its zero line 0; none on any other line, or on a row of switches.
    pub fn level_on_line(&self, line: usize) -> Option<i64> {
        let level = self.level_toward(line)?;
        let levels = GAUGE_LEVELS as usize;
        let is_on_gauge = (self.zero_line() - levels..=self.zero_line() + levels).contains(&line);
        is_on_gauge.then_some(level)
    }

    /// The level of a gauge a line stands at, a line above its top standing at the top and one below its bottom at
    /// the bottom, as a drag past either end holds there; none on a row of switches.
    pub fn level_toward(&self, line: usize) -> Option<i64> {
        let HeldSteps::Numbers(_) = self.held else { return None };
        let from_zero = self.zero_line() as i64 - i64::try_from(line).ok()?;
        Some(from_zero.clamp(-GAUGE_LEVELS, GAUGE_LEVELS))
    }

    /// The remarks, the lock's reason after them, each wrapped to the width.
    fn remarks(&self) -> Vec<Text> {
        let remarks =
            self.editor.remarks(self.held).into_iter().chain(self.lock.map(str::to_string));
        remarks.flat_map(|remark| wrapped(&remark, self.width)).collect()
    }

    /// The line the steps' numbers stand on.
    fn numbers_line(&self) -> usize {
        self.remarks().len() + NUMBERS_FROM_REMARKS
    }

    /// The line a gauge's zero line, the rule between its levels above and below zero, stands on.
    fn zero_line(&self) -> usize {
        self.numbers_line() + STEPS_FROM_NUMBERS + GAUGE_LEVELS as usize
    }

    /// The steps shown: as many as the width has room for, those around the cursor's step.
    fn window(&self) -> VisibleRowSteps {
        let room = RowGrid::cells_room(CELL_WIDTH, self.width);
        VisibleRowSteps::around(self.held.count(), self.step, room)
    }

    /// Which steps show, where not every step does; nothing where every one does.
    fn steps_shown(&self) -> String {
        let (window, count) = (self.window(), self.held.count());
        if window.count() >= count {
            return String::new();
        }
        let before = if window.first > 0 { marks::MSG_MORE_BEFORE } else { "" };
        let after = if window.last < count { marks::MSG_MORE_AFTER } else { "" };
        let words = [
            (fill::BEFORE, before.into()),
            (fill::FIRST, (window.first + 1).into()),
            (fill::LAST, window.last.into()),
            (fill::AFTER, after.into()),
        ];
        named(marks::MSG_STEPS_SHOWN, &words)
    }

    /// The row's grid: the remarks, the cursor's step's note beside which steps show, the steps' numbers, the row's
    /// lines, and the rules around them.
    fn grid(&self) -> RowGrid {
        let count = self.window().count();
        let note = self.editor.step_note(self.held, self.step).unwrap_or_default();
        let remark = |text: Text| RowGridLine::Heading {
            text: text.text(),
            style: HeadingStyle::Dim,
            steps_text: String::new(),
        };
        let mut lines: Vec<RowGridLine> = self.remarks().into_iter().map(remark).collect();
        lines.extend([
            RowGridLine::Heading {
                text: note,
                style: HeadingStyle::Plain,
                steps_text: self.steps_shown(),
            },
            RowGridLine::Rule(RuledLineKind::Top),
            self.row(StepLine::Numbers, |step| (step + 1).to_string()),
            RowGridLine::Rule(RuledLineKind::Inner),
        ]);
        lines.extend(self.own_lines());
        lines.push(RowGridLine::Rule(RuledLineKind::Bottom));
        RowGrid { lines, cell_width: CELL_WIDTH, count }
    }

    /// The row's own lines: a line of switches; a gauge; a line of numbers; or a bar's strokes over their accents.
    fn own_lines(&self) -> Vec<RowGridLine> {
        match self.held {
            HeldSteps::Switches(switches) => {
                vec![self.row(StepLine::Own, |step| switch_text(switches[step]))]
            }
            HeldSteps::Numbers(numbers) => self.gauge(numbers),
            HeldSteps::Slots(slots) => {
                let shown = |step: usize| slots[step].map(|value| value.to_string());
                vec![self.row(StepLine::Own, |step| shown(step).unwrap_or_default())]
            }
            HeldSteps::Amounts(held) => {
                vec![self.row(StepLine::Own, |step| held.amounts[step].to_string())]
            }
            HeldSteps::Bar(bar) => {
                let strokes = &bar.strokes;
                vec![
                    self.row(StepLine::Own, |step| strokes[step].stroke.mark()),
                    self.row(StepLine::Accent, |step| switch_text(strokes[step].is_accented)),
                ]
            }
        }
    }

    /// A gauge's lines: its levels above zero, its zero line, its levels below zero, then the line of its numbers, the
    /// row's label beside them.
    fn gauge(&self, numbers: &[Option<i64>]) -> Vec<RowGridLine> {
        let VisibleRowSteps { first, last } = self.window();
        let level_line = |level: i64| {
            let fill = |number: &Option<i64>| {
                number.map_or(GaugeFill::Empty, |number| gauge_fill(number, level))
            };
            RowGridLine::Gauge(numbers[first..last].iter().map(fill).collect())
        };
        let mut lines: Vec<RowGridLine> = (1..=GAUGE_LEVELS).rev().map(level_line).collect();
        lines.push(RowGridLine::Rule(RuledLineKind::Inner));
        lines.extend((1..=GAUGE_LEVELS).map(|level| level_line(-level)));
        lines.push(self.row(StepLine::Own, |step| number_text(numbers[step])));
        lines
    }

    /// A line of the steps shown, each cell's text by its step: the steps' numbers, bold under their label; or the
    /// row's own line under its label, the cursor on the cursor's step.
    fn row(&self, line: StepLine, text: impl Fn(usize) -> String) -> RowGridLine {
        let (label, selected) = match line {
            StepLine::Numbers => (self.editor.numbers_label, None),
            StepLine::Own => (self.editor.label, Some(self.step)),
            StepLine::Accent => (accompaniment::MSG_ACCENT_ROW_LABEL, None),
        };
        let VisibleRowSteps { first, last } = self.window();
        RowGridLine::Row {
            label: label.to_string(),
            cells: (first..last).map(|step| (step, text(step))).collect(),
            selected,
            bold: line == StepLine::Numbers,
        }
    }
}

/// A line of a row's steps: the steps' numbers, the row's own line, or a bar's accents under its strokes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StepLine {
    Numbers,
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
    use llamatron_model::objects::groove::CELLS;
    use llamatron_model::pages::own_editors::{CellLength, HeldAmounts};

    use super::*;
    use crate::drawn::{Role, DOTS_DOWN};

    /// A width every step of these rows fits in.
    const WIDE: usize = 200;

    fn editor(setting: llamatron_core::editing::setting::SettingId) -> &'static OwnEditor {
        OwnEditor::of(setting).expect("an editor")
    }

    fn drawing<'a>(
        editor: &'a OwnEditor,
        held: &'a HeldSteps,
        step: usize,
        width: usize,
    ) -> StepRowDrawing<'a> {
        StepRowDrawing { editor, held, step, lock: None, width }
    }

    #[test]
    fn a_click_on_a_switch_finds_its_step_and_nothing_off_the_row() {
        let held = HeldSteps::Switches(vec![false, true, false]);
        let drawing = drawing(editor(RUSH_STEPS.id()), &held, 0, WIDE);
        let lines = drawing.drawing().lines;
        let first_step_line = drawing.numbers_line() + STEPS_FROM_NUMBERS;
        let on = lines[first_step_line].find(marks::MSG_TOGGLE_ON).expect("a switch on");
        let column = lines[first_step_line][..on].chars().count();
        assert_eq!(drawing.step_on_cell(first_step_line, column), Some(1));
        assert_eq!(drawing.step_on_cell(first_step_line, 0), None, "the label");
        assert_eq!(drawing.level_on_line(first_step_line), None, "switches have no levels");
    }

    #[test]
    fn a_gauge_rises_to_its_number_and_tells_each_lines_level() {
        let number = 2;
        let held = HeldSteps::Numbers(vec![Some(number), None]);
        let drawing = drawing(editor(OFFSETS.id()), &held, 0, WIDE);
        let drawn = drawing.drawing();
        let lines = &drawn.lines;
        let zero_line = drawing.zero_line();
        let top_lit = zero_line - number as usize;
        let lit: Vec<usize> =
            drawn.boxes_of(Role::Gauge).iter().map(|bar| (bar.top / DOTS_DOWN) as usize).collect();
        assert_eq!(lit, (top_lit..zero_line).collect::<Vec<_>>(), "lit up to its number");
        assert_eq!(drawing.level_on_line(top_lit), Some(number));
        assert_eq!(drawing.level_on_line(zero_line), Some(0));
        let numbers_line = drawing.numbers_line();
        assert_eq!(drawing.level_on_line(numbers_line), None, "the numbers are no level");
        assert_eq!(
            drawing.level_toward(numbers_line),
            Some(GAUGE_LEVELS),
            "above holds at the top"
        );
        assert_eq!(drawing.level_toward(lines.len()), Some(-GAUGE_LEVELS), "below at the bottom");
        let numbers = &lines[numbers_line];
        let second = numbers.find(" 2 ").expect("the second step's number");
        let column = numbers[..=second].chars().count();
        assert_eq!(drawing.step_on_cell(top_lit, column), Some(1));
    }

    #[test]
    fn a_row_too_wide_for_its_width_shows_the_steps_around_the_cursor_and_says_which() {
        let count = 32;
        let held = HeldSteps::Amounts(HeldAmounts {
            amounts: vec![0; count],
            cell: CellLength::default(),
        });
        let narrow = 60;
        let last = count - 1;
        let drawing = drawing(editor(CELLS.id()), &held, last, narrow);
        let lines = drawing.drawing().lines;
        let window = drawing.window();
        assert!(window.count() < count && window.last == count, "{window:?}");
        let numbers = &lines[drawing.numbers_line()];
        assert!(numbers.contains(&count.to_string()), "the cursor's cell shows: {numbers}");
        assert!(!numbers.contains(" 1 "), "the first cell does not: {numbers}");
        assert!(lines.iter().all(|line| line.chars().count() <= narrow), "{lines:?}");
        let shown = lines.iter().any(|line| line.contains(marks::MSG_MORE_BEFORE.trim()));
        assert!(shown, "the cells before are said to be there");
    }
}
