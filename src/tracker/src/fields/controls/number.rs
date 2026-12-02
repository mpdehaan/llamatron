// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number field: a whole number between two ends, either of which may be open, which `[` and `]` step by a stride
//! that may grow with the number, and ENTER asks to be typed.

use llamatron_names::{label_keys, page_names};
use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Enter, Field, KeysAt};
use crate::fields::question::{KeyOutcome, Question};
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// How far [ and ] step a number field, by the number it holds below each bound, and past the last.
pub type Strides = (&'static [(i64, i64)], i64);
/// A step of one, whatever the number.
pub const STEPS_OF_ONE: Strides = (&[], 1);

/// How far a field of strides steps from a number.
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

/// A number kept between its ends, either of which may be open.
pub fn within(number: i64, lowest: Option<i64>, highest: Option<i64>) -> i64 {
    let number = lowest.map_or(number, |low| number.max(low));
    highest.map_or(number, |high| number.min(high))
}

/// The keys that ask for a number to be typed: ENTER, or Space too where Space has nothing else to do there, or no key
/// for a number that is only stepped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypedWith {
    #[default]
    Enter,
    SpaceOrEnter,
    NoKey,
}

/// A whole number: the number it holds, if any, its ends, the number it starts from where it holds none, how far
/// [ and ] step it from the number it holds, growing as it grows on a gauge of times or hertz, what its prompt asks
/// where that is more than its row's label, and the keys that open the prompt.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub number: Option<i64>,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub start: i64,
    pub strides: Strides,
    pub prompt: Option<String>,
    pub typed_with: TypedWith,
}

impl Number {
    /// The number shown: the one held, or the one it starts from.
    pub fn shown(&self) -> String {
        self.number.unwrap_or(self.start).to_string()
    }

    /// What [ or ] makes of it: the number stepped by its stride from the number it holds, kept between its ends.
    pub fn adjusted(&self, offset: i64) -> Edit {
        let step = self.number.map_or(1, |held| stride(self.strides, held));
        let from = self.number.unwrap_or(self.start);
        Edit::Number(within(from + offset * step, self.lowest, self.highest))
    }

    /// What ENTER makes of it: a prompt of a title for the number typed.
    pub fn entered(&self, title: &str) -> Question {
        Question::Number {
            title: title.to_string(),
            value: self.number.unwrap_or(self.start),
            lowest: self.lowest,
            highest: self.highest,
        }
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
        Number::adjusted(self, offset)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        let title = self.prompt.as_deref().unwrap_or(&row.label);
        KeyOutcome::OpenDialog(Number::entered(self, title))
    }

    fn enter(&self) -> Option<Enter> {
        match self.typed_with {
            TypedWith::NoKey => None,
            TypedWith::Enter | TypedWith::SpaceOrEnter => Enter::with_legend(legends::What::EDIT),
        }
    }

    fn enter_key(&self, what: &str, at: &KeysAt) -> KeyItem {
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

    /// Steps of one below 10, of 5 below 100, and of 50 past it.
    const GROWING: Strides = (&[(10, 1), (100, 5)], 50);

    #[test]
    fn a_number_steps_by_its_stride_and_stops_at_its_ends() {
        let lowest = 0;
        let highest = 200;
        let held = 40;
        let start = 7;
        let number = Number {
            number: Some(held),
            lowest: Some(lowest),
            highest: Some(highest),
            start,
            strides: GROWING,
            prompt: None,
            typed_with: TypedWith::Enter,
        };
        let stride_at_held = 5;
        let up = 1;
        let down = -1;
        assert_eq!(number.adjusted(up), Edit::Number(held + stride_at_held));
        assert_eq!(number.adjusted(down), Edit::Number(held - stride_at_held));
        let empty = Number {
            number: None,
            ..number.clone()
        };
        assert_eq!(empty.shown(), start.to_string());
        assert_eq!(empty.adjusted(up), Edit::Number(start + 1));
        let near_top = Number {
            number: Some(highest - 1),
            ..number
        };
        assert_eq!(near_top.adjusted(up), Edit::Number(highest));
    }

    #[test]
    fn enter_asks_for_the_number_held_between_its_ends() {
        let title = "Channel";
        let held = 3;
        let lowest = 1;
        let highest = 16;
        let number = Number {
            number: Some(held),
            lowest: Some(lowest),
            highest: Some(highest),
            start: lowest,
            strides: STEPS_OF_ONE,
            prompt: None,
            typed_with: TypedWith::Enter,
        };
        assert_eq!(
            number.entered(title),
            Question::Number {
                title: title.to_string(),
                value: held,
                lowest: Some(lowest),
                highest: Some(highest),
            }
        );
    }
}
