// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field with a whole number.

use llamatron_names::{label_keys, page_names};
use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Enter, Field, KeyContext};
use crate::fields::question::{DividedRange, KeyOutcome, Question};
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// Pairs of a bound and the step size for numbers below it, and the step size for all other
/// numbers.
pub type Strides = (&'static [(i64, i64)], i64);
pub const STEPS_OF_ONE: Strides = (&[], 1);

/// How many steps a held key takes at a time, over a range at least this long.
const HELD_PACE: i64 = 2;
const LONG_RANGE: i64 = 50;

fn stride(strides: Strides, number: i64) -> i64 {
    let (bounds, longest) = strides;
    if bounds.is_empty() {
        return longest;
    }
    bounds
        .iter()
        .find(|(below, _)| number < *below)
        .map_or(longest, |(_, stride)| *stride)
}

/// A number moved some steps of a stride, landing on the stride's multiples: one between them goes to the next
/// multiple in the direction moved, such as 37 to 40 up or to 35 down by fives, and a multiple moves by whole strides.
fn stepped_on_grid(from: i64, offset: i64, stride: i64) -> i64 {
    let below = from.div_euclid(stride) * stride;
    if from == below || offset == 0 {
        return from + offset * stride;
    }
    if offset > 0 {
        below + offset * stride
    } else {
        below + (offset + 1) * stride
    }
}

pub fn clamp_number(number: i64, lowest: Option<i64>, highest: Option<i64>) -> i64 {
    let number = lowest.map_or(number, |low| number.max(low));
    highest.map_or(number, |high| number.min(high))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypedWith {
    #[default]
    Enter,
    SpaceOrEnter,
    NoKey,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub number: Option<i64>,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub start: i64,
    pub strides: Strides,
    pub prompt: Option<String>,
    pub typed_with: TypedWith,
    pub divisor: Option<i64>,
}

impl Number {
    pub fn shown(&self) -> String {
        self.number.unwrap_or(self.start).to_string()
    }

    pub fn step(&self, offset: i64) -> Edit {
        let step = self.number.map_or(1, |number| stride(self.strides, number));
        let from = self.number.unwrap_or(self.start);
        Edit::Number(clamp_number(
            stepped_on_grid(from, offset, step),
            self.lowest,
            self.highest,
        ))
    }

    pub fn held_step(&self, offset: i64) -> Edit {
        let is_long = match (self.lowest, self.highest) {
            (Some(lowest), Some(highest)) => highest - lowest >= LONG_RANGE,
            _ => false,
        };
        let pace = if is_long { HELD_PACE } else { 1 };
        self.step(offset * pace)
    }

    pub fn question(&self, title: &str) -> Question {
        let title = title.to_string();
        let value = self.number.unwrap_or(self.start);
        if let Some(range) = self.divided_range() {
            return Question::Divided {
                title,
                value,
                range,
            };
        }
        Question::Number {
            title,
            value,
            lowest: self.lowest,
            highest: self.highest,
        }
    }

    fn divided_range(&self) -> Option<DividedRange> {
        Some(DividedRange {
            lowest: self.lowest?,
            highest: self.highest?,
            divisor: self.divisor?,
        })
    }
}

impl Widget for Number {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.shown()).draw(width, map)
    }
}

impl Control for Number {
    fn is_steppable(&self) -> bool {
        true
    }

    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn step_edit(&self, offset: i64) -> Edit {
        Number::step(self, offset)
    }

    fn held_step_edit(&self, offset: i64) -> Edit {
        self.held_step(offset)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        let title = self.prompt.as_deref().unwrap_or(&row.label);
        KeyOutcome::OpenDialog(Number::question(self, title))
    }

    fn enter(&self) -> Option<Enter> {
        match self.typed_with {
            TypedWith::NoKey => None,
            TypedWith::Enter | TypedWith::SpaceOrEnter => Enter::with_legend(legends::What::EDIT),
        }
    }

    fn enter_key(&self, what: &str, at: &KeyContext) -> KeyItem {
        let enter = at.bind(&Keys::ENTER).saying(what);
        if self.typed_with != TypedWith::SpaceOrEnter {
            return enter;
        }
        let space_too = enter.with_keys(vec![label_keys::SPACE, page_names::ENTER]);
        space_too.named(legends::KeyName::SPACE_ENTER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROWING: Strides = (&[(10, 1), (100, 5)], 50);
    const FIVES: Strides = (&[], 5);

    #[test]
    fn a_number_between_its_strides_steps_to_the_next_one_and_a_stored_number_stays() {
        let between = 37;
        let (lowest, highest) = (-100, 100);
        let number = Number {
            number: Some(between),
            lowest: Some(0),
            highest: Some(highest),
            start: 0,
            strides: FIVES,
            prompt: None,
            typed_with: TypedWith::Enter,
            divisor: None,
        };
        let (up, down) = (1, -1);
        let (next_up, next_down) = (40, 35);
        assert_eq!(number.step(up), Edit::Number(next_up));
        assert_eq!(number.step(down), Edit::Number(next_down));
        assert_eq!(number.shown(), between.to_string());
        let on_the_grid = Number {
            number: Some(next_up),
            ..number.clone()
        };
        let (fives_up, fives_down) = (45, 35);
        assert_eq!(on_the_grid.step(up), Edit::Number(fives_up));
        assert_eq!(on_the_grid.step(down), Edit::Number(fives_down));
        let below_zero = -7;
        let bipolar = Number {
            number: Some(below_zero),
            lowest: Some(lowest),
            ..number
        };
        let (bipolar_up, bipolar_down) = (-5, -10);
        assert_eq!(bipolar.step(up), Edit::Number(bipolar_up));
        assert_eq!(bipolar.step(down), Edit::Number(bipolar_down));
    }

    #[test]
    fn a_number_steps_by_its_stride_and_stops_at_its_ends() {
        let lowest = 0;
        let highest = 200;
        let current = 40;
        let start = 7;
        let number = Number {
            number: Some(current),
            lowest: Some(lowest),
            highest: Some(highest),
            start,
            strides: GROWING,
            prompt: None,
            typed_with: TypedWith::Enter,
            divisor: None,
        };
        let stride_at_held = 5;
        let up = 1;
        let down = -1;
        assert_eq!(
            number.held_step(up),
            Edit::Number(current + stride_at_held * HELD_PACE)
        );
        let short = Number {
            lowest: Some(current),
            highest: Some(current + LONG_RANGE - 1),
            ..number.clone()
        };
        assert_eq!(short.held_step(up), short.step(up));
        assert_eq!(number.step(up), Edit::Number(current + stride_at_held));
        assert_eq!(number.step(down), Edit::Number(current - stride_at_held));
        let empty = Number {
            number: None,
            ..number.clone()
        };
        assert_eq!(empty.shown(), start.to_string());
        assert_eq!(empty.step(up), Edit::Number(start + 1));
        let near_top = Number {
            number: Some(highest - 1),
            ..number
        };
        assert_eq!(near_top.step(up), Edit::Number(highest));
    }

    #[test]
    fn enter_asks_for_the_number_held_between_its_ends() {
        let title = "Channel";
        let current = 3;
        let lowest = 1;
        let highest = 16;
        let number = Number {
            number: Some(current),
            lowest: Some(lowest),
            highest: Some(highest),
            start: lowest,
            strides: STEPS_OF_ONE,
            prompt: None,
            typed_with: TypedWith::Enter,
            divisor: None,
        };
        assert_eq!(
            number.question(title),
            Question::Number {
                title: title.to_string(),
                value: current,
                lowest: Some(lowest),
                highest: Some(highest),
            }
        );
    }
}
