// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every drawing of a row of steps can be asked: how it is drawn, and which step and which level of its gauge are
//! under the pointer.

use llamatron_model::pages::own_editors::HeldSteps;
use llamatron_strings::marks;

use crate::drawn::Drawing;

/// How many lines a gauge has above its zero line, and how many below, a level a line.
pub const GAUGE_LEVELS: i64 = 7;

pub trait StepDrawing {
    fn drawing(&self) -> Drawing;

    /// The step whose cell is at a line and a column, counted from 0; a step's cell includes its number.
    fn step_on_cell(&self, line: usize, column: usize) -> Option<usize>;

    /// The line of a gauge's zero; None where the steps have no gauge.
    fn zero_line(&self) -> Option<usize>;

    /// The level of the gauge on a line, 0 on its zero line; None on any line that is not the gauge's.
    fn level_on_line(&self, line: usize) -> Option<i64> {
        let (zero, levels) = (self.zero_line()?, GAUGE_LEVELS as usize);
        (zero - levels..=zero + levels).contains(&line).then(|| self.level_toward(line))?
    }

    /// The level that a drag to a line sets: the top level above the gauge and the bottom level below it.
    fn level_toward(&self, line: usize) -> Option<i64> {
        let from_zero = self.zero_line()? as i64 - i64::try_from(line).ok()?;
        Some(from_zero.clamp(-GAUGE_LEVELS, GAUGE_LEVELS))
    }
}

/// A step's value as text, blank for a step without one.
pub(crate) fn step_text(held: &HeldSteps, step: usize) -> String {
    match held {
        HeldSteps::Switches(switches) => switch_text(switches[step]),
        HeldSteps::Numbers(numbers) => number_text(numbers[step]),
        HeldSteps::Slots(slots) => slots[step].map(|value| value.to_string()).unwrap_or_default(),
        HeldSteps::Amounts(held) => held.amounts[step].to_string(),
        HeldSteps::Bar(bar) => bar.strokes[step].stroke.mark(),
    }
}

/// A switch's mark, on or off.
pub(crate) fn switch_text(is_on: bool) -> String {
    if is_on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }.to_string()
}

/// A step's number, blank for none, with a mark where it is past the gauge's top or bottom.
fn number_text(number: Option<i64>) -> String {
    let Some(number) = number else { return String::new() };
    let past = match number {
        _ if number > GAUGE_LEVELS => marks::MSG_OVER_THE_TOP_MARK,
        _ if number < -GAUGE_LEVELS => marks::MSG_UNDER_THE_BOTTOM_MARK,
        _ => "",
    };
    format!("{number}{past}")
}
