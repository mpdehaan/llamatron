// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice field: one of a fixed list of choices, which `[` and `]` step through in the list's order, stopping at both
//! ends, and ENTER opens the picker of, on the choice it holds.

use crate::fields::field::{stepped, Edit};
use crate::ui::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// One of a list of choices: the choices, the one held, the names the picker shows for them where those are not the
/// choices themselves, and the one the picker opens on where that is not the one held.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub choices: Vec<String>,
    pub current: String,
    pub names: Option<Vec<String>>,
    pub picked: Option<String>,
}

impl Choice {
    /// What [ or ] makes of it: the next choice in the list's order.
    pub fn adjusted(&self, offset: i64) -> Edit {
        Edit::Choice(stepped(&self.choices, &self.current, offset))
    }

    /// What ENTER makes of it: the picker of a title, opening on the choice picked or held.
    pub fn entered(&self, title: &str) -> Edit {
        let opens_on = self.picked.as_deref().unwrap_or(&self.current);
        let place = self
            .choices
            .iter()
            .position(|choice| choice == opens_on)
            .unwrap_or(0);
        let options = self.names.clone().unwrap_or_else(|| self.choices.clone());
        Edit::AskChoice {
            title: title.to_string(),
            options,
            current: place,
            choices: self.choices.clone(),
        }
    }
}

impl Widget for Choice {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.current).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.current).draw(width, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice_of(choices: &[&str], current: &str) -> Choice {
        Choice {
            choices: choices.iter().map(|each| each.to_string()).collect(),
            current: current.to_string(),
            names: None,
            picked: None,
        }
    }

    #[test]
    fn a_choice_steps_in_its_lists_order_and_stops_at_both_ends() {
        let first = "1/16";
        let middle = "1/8";
        let last = "1/4";
        let choice = choice_of(&[first, middle, last], middle);
        let up = 1;
        let down = -1;
        assert_eq!(choice.adjusted(up), Edit::Choice(last.to_string()));
        assert_eq!(choice.adjusted(down), Edit::Choice(first.to_string()));
        let at_last = choice_of(&[first, middle, last], last);
        assert_eq!(at_last.adjusted(up), Edit::Choice(last.to_string()));
    }

    #[test]
    fn enter_opens_the_picker_on_the_choice_picked_with_its_names() {
        let title = "Step size";
        let first = "1/16";
        let second = "1/8";
        let first_name = "sixteenth";
        let second_name = "eighth";
        let names = vec![first_name.to_string(), second_name.to_string()];
        let choice = Choice {
            names: Some(names.clone()),
            picked: Some(second.to_string()),
            ..choice_of(&[first, second], first)
        };
        let Edit::AskChoice {
            options, current, ..
        } = choice.entered(title)
        else {
            panic!("ENTER opens a picker");
        };
        let second_place = 1;
        assert_eq!(options, names);
        assert_eq!(current, second_place);
    }
}
