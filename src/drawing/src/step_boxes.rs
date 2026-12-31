// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a row of steps among the other settings of a box: a separate cell for each step, with its number over it. A
//! switch is a square that is solid when it is on. A number is a bar that goes up or down from the middle of its cell,
//! with the number under it.

use llamatron_model::pages::own_editors::HeldSteps;

use crate::drawn::{Dot, DotArea, Drawing, LineKind, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::pattern_grid::{cell_outline, line_middle};
use crate::step_drawing::{step_text, StepDrawing, GAUGE_LEVELS};
use crate::text::Text;
use crate::vertical_gauge::{bar_box, gauge_fill};
use crate::Styles;

/// How many characters across a step is, and how many dots of them are clear on each side of its frame.
const SWITCH_COLUMNS: usize = 3;
const NUMBER_COLUMNS: usize = 5;
const GAP_DOTS: u32 = 1;
/// The line that the cells start on, under the steps' numbers.
const CELLS_LINE: usize = 1;
const GAUGE_LINES: usize = 2 * GAUGE_LEVELS as usize + 1;

/// The steps, the one that the cursor is on, and the most steps that the row can have. The drawing is always as wide as
/// the most steps, so that nothing beside it moves when steps are added.
pub struct StepBoxesDrawing<'a> {
    pub held: &'a HeldSteps,
    pub step: usize,
    pub most: usize,
}

impl StepDrawing for StepBoxesDrawing<'_> {
    fn drawing(&self) -> Drawing {
        let mut lines = vec![self.line(Styles::DIM, |step| (step + 1).to_string())];
        lines.resize(self.value_line(), Text::default());
        lines.push(self.line(Styles::PLAIN, |step| self.value_text(step)));
        let mut drawing = Drawing { line_kind: LineKind::EditedRow, ..Drawing::from_lines(&lines) };
        drawing.primitives = (0..self.held.count()).flat_map(|step| self.cell(step)).collect();
        if self.step < self.held.count() {
            drawing.primitives.push(cell_outline(self.across(self.step), self.down()));
        }
        drawing.widen_to(self.column(self.most));
        drawing
    }

    fn step_on_cell(&self, line: usize, column: usize) -> Option<usize> {
        let step = column / self.columns();
        (line <= self.value_line() && step < self.held.count()).then_some(step)
    }

    fn zero_line(&self) -> Option<usize> {
        matches!(self.held, HeldSteps::Numbers(_)).then_some(CELLS_LINE + GAUGE_LEVELS as usize)
    }
}

impl StepBoxesDrawing<'_> {
    fn columns(&self) -> usize {
        match self.held {
            HeldSteps::Switches(_) => SWITCH_COLUMNS,
            _ => NUMBER_COLUMNS,
        }
    }

    fn value_line(&self) -> usize {
        self.zero_line().map_or(CELLS_LINE, |_| CELLS_LINE + GAUGE_LINES)
    }

    /// Nothing for a switch, whose cell shows whether it is on.
    fn value_text(&self, step: usize) -> String {
        match self.held {
            HeldSteps::Switches(_) => String::new(),
            _ => step_text(self.held, step),
        }
    }

    fn line(&self, style: &str, text: impl Fn(usize) -> String) -> Text {
        let mut line = Text::default();
        for step in 0..self.held.count() {
            line.append_cell(&text(step), self.columns(), style);
        }
        line
    }

    fn column(&self, step: usize) -> usize {
        step * self.columns()
    }

    /// The dots across that a step's frame is between.
    fn across(&self, step: usize) -> (u32, u32) {
        let left = self.column(step) as u32 * DOTS_ACROSS;
        let right = self.column(step + 1) as u32 * DOTS_ACROSS;
        (left + GAP_DOTS, right - GAP_DOTS)
    }

    /// The dots down that a step's cell and its value are between.
    fn down(&self) -> (u32, u32) {
        (CELLS_LINE as u32 * DOTS_DOWN, (self.value_line() as u32 + 1) * DOTS_DOWN)
    }

    /// A step's frame and what fills it. A gauge's frame ends over the line of the numbers.
    fn cell(&self, step: usize) -> Vec<Primitive> {
        let (top, bottom) = self.down();
        let numbers = self.zero_line().map_or(0, |_| DOTS_DOWN);
        let (across, down) = (self.across(step), (top, bottom - numbers));
        let mut shapes = frame(across, down);
        match self.held {
            HeldSteps::Switches(switches) if switches[step] => shapes.push(filled(across, down)),
            HeldSteps::Numbers(numbers) => shapes.extend(self.bar(step, numbers[step])),
            _ => {}
        }
        shapes
    }

    fn bar(&self, step: usize, number: Option<i64>) -> Vec<Primitive> {
        let Some(zero) = self.zero_line() else { return Vec::new() };
        let ((left, right), middle) = (self.across(step), line_middle(zero as u32));
        let zero_line = line((left, middle), (right, middle));
        let place = (self.column(step), self.columns());
        let level_box = |level: i64| {
            let fill = gauge_fill(number?, level);
            bar_box(fill, (zero as i64 - level) as u32, place)
        };
        let boxes = (-GAUGE_LEVELS..=GAUGE_LEVELS).filter_map(level_box);
        std::iter::once(zero_line).chain(boxes).collect()
    }
}

fn line((from_x, from_y): (u32, u32), (to_x, to_y): (u32, u32)) -> Primitive {
    let (from, to) = (Dot { x: from_x, y: from_y }, Dot { x: to_x, y: to_y });
    Primitive::Line { from, to, role: Role::GridFrame }
}

fn filled((left, right): (u32, u32), (top, bottom): (u32, u32)) -> Primitive {
    let area = DotArea { left, top, width: right - left, height: bottom - top };
    Primitive::Box { area, role: Role::Gauge }
}

fn frame((left, right): (u32, u32), (top, bottom): (u32, u32)) -> Vec<Primitive> {
    vec![
        line((left, top), (right, top)),
        line((right, top), (right, bottom)),
        line((left, bottom), (right, bottom)),
        line((left, top), (left, bottom)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: usize = 16;

    #[test]
    fn a_click_finds_its_step_and_a_line_of_a_gauge_its_level() {
        let held = HeldSteps::Numbers(vec![Some(1), None, Some(-1)]);
        let drawing = StepBoxesDrawing { held: &held, step: 0, most: MOST };
        let zero = drawing.zero_line().expect("a gauge");
        let last = held.count() - 1;
        assert_eq!(drawing.step_on_cell(zero, drawing.column(last)), Some(last));
        assert_eq!(drawing.step_on_cell(zero, drawing.column(last + 1)), None, "past the last");
        assert_eq!(drawing.level_on_line(zero - 1), Some(1));
        assert_eq!(drawing.level_on_line(0), None, "the steps' numbers have no level");
        assert_eq!(drawing.level_toward(0), Some(GAUGE_LEVELS), "a drag past the top");
    }
}
