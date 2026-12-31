// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a row of steps on a page of its own: remarks that say what a step does, what the cursor's step plays, and a grid
//! of the steps with a label beside each line. Where not every step fits, it draws those around the cursor and says
//! which they are.

use llamatron_model::objects::generators::accompaniment;
use llamatron_model::pages::own_editors::{EditorPlace, HeldSteps, OwnEditor};
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named};

use crate::drawn::{Drawing, LineKind};
use crate::pattern_grid::{RuledLineKind, CELL_WIDTH};
use crate::row_grid::{HeadingStyle, RowGrid, RowGridLine, VisibleRowSteps};
use crate::step_drawing::{step_text, switch_text, StepDrawing, GAUGE_LEVELS};
use crate::text::Text;
use crate::vertical_gauge::{gauge_fill, GaugeFill};
use crate::wrapped;

/// How many lines below the remarks the steps' numbers stand: under the line about the cursor's step and the top rule.
const NUMBERS_FROM_REMARKS: usize = 2;
/// How many lines below the steps' numbers the row's first line stands: under the rule between.
const STEPS_FROM_NUMBERS: usize = 2;
/// How far from the drawing's end the row's own line stands: over the bottom rule.
const OWN_LINE_FROM_END: usize = 2;

/// A row of steps as the setting stores them, its cursor on a step, drawn at a width; the reason it cannot be changed
/// where it is locked.
pub struct StepRowDrawing<'a> {
    pub editor: &'a OwnEditor,
    pub held: &'a HeldSteps,
    pub step: usize,
    pub lock: Option<&'a str>,
    pub width: usize,
}

impl StepDrawing for StepRowDrawing<'_> {
    fn drawing(&self) -> Drawing {
        Drawing { line_kind: LineKind::EditedRow, ..self.grid().drawing(self.width) }
    }

    fn step_on_cell(&self, line: usize, column: usize) -> Option<usize> {
        let grid = self.grid();
        let last_line = grid.lines.len().checked_sub(OWN_LINE_FROM_END)?;
        let is_on_row = (self.numbers_line()..=last_line).contains(&line);
        let step = self.window().first + grid.place_at(column).filter(|_| is_on_row)?;
        (step < self.window().last).then_some(step)
    }

    fn zero_line(&self) -> Option<usize> {
        let zero_line = self.numbers_line() + STEPS_FROM_NUMBERS + GAUGE_LEVELS as usize;
        matches!(self.held, HeldSteps::Numbers(_)).then_some(zero_line)
    }
}

impl StepRowDrawing<'_> {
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

    /// The line of the steps' values, under the gauge of a row of numbers and over the accents of a bar.
    fn own_lines(&self) -> Vec<RowGridLine> {
        let values = self.row(StepLine::Own, |step| step_text(self.held, step));
        match self.held {
            HeldSteps::Numbers(numbers) => {
                let mut lines = self.gauge(numbers);
                lines.push(values);
                lines
            }
            HeldSteps::Bar(bar) => {
                let accent = |step: usize| switch_text(bar.strokes[step].is_accented);
                vec![values, self.row(StepLine::Accent, accent)]
            }
            _ => vec![values],
        }
    }

    /// A gauge's lines: its levels above zero, its zero line and its levels below zero.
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
        lines
    }

    /// A line of the steps shown, each cell's text by its step: the steps' numbers, bold under their label; or the
    /// row's own line under its label, the cursor on the cursor's step.
    fn row(&self, line: StepLine, text: impl Fn(usize) -> String) -> RowGridLine {
        let numbers_label = match self.editor.place {
            EditorPlace::Page { numbers_label, .. } => numbers_label,
            EditorPlace::Field => "",
        };
        let (label, selected) = match line {
            StepLine::Numbers => (numbers_label, None),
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

#[cfg(test)]
mod tests {
    use llamatron_model::objects::groove::CELLS;
    use llamatron_model::pages::own_editors::{CellLength, HeldAmounts};
    use llamatron_synthesis::synth::oscillators::sid::ARPEGGIO;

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
    fn a_gauge_rises_to_its_number_and_tells_each_lines_level() {
        let number = 2;
        let held = HeldSteps::Numbers(vec![Some(number), None]);
        let drawing = drawing(editor(ARPEGGIO.id()), &held, 0, WIDE);
        let drawn = drawing.drawing();
        let lines = &drawn.lines;
        let zero_line = drawing.zero_line().expect("a gauge");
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
        assert_eq!(drawing.step_on_cell(top_lit, 0), None, "the label");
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
