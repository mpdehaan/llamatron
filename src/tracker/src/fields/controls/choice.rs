// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice field: one of a fixed list of choices, which `[` and `]` step through in the list's order, stopping at both
//! ends, and ENTER opens the picker of, on the choice it holds.

use llamatron_model::file::data::Data;

use crate::fields::controls::{plain_value_to_store, Control};
use crate::fields::field::{stepped, Edit, Field};
use crate::fields::question::{KeyOutcome, Question};
use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// One of a list of choices: the choices, the one held, the one that leaves the setting out where the list holds one,
/// the names the picker shows for them where those are not the choices themselves, and the one the picker opens on
/// where that is not the one held.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub choices: Vec<String>,
    pub current: String,
    pub leaves_out: Option<String>,
    pub names: Option<Vec<String>>,
    pub picked: Option<String>,
}

impl Choice {
    /// What [ or ] makes of it: the next choice in the list's order.
    pub fn adjusted(&self, offset: i64) -> Edit {
        Edit::Choice(stepped(&self.choices, &self.current, offset))
    }

    /// What ENTER makes of it: the picker of a title, opening on the choice picked or held.
    pub fn entered(&self, title: &str) -> Question {
        let opens_on = self.picked.as_deref().unwrap_or(&self.current);
        let options = self.names.clone().unwrap_or_else(|| self.choices.clone());
        Question::choice_starting_at(title, options, self.choices.clone(), opens_on)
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

impl Control for Choice {
    fn is_steppable(&self) -> bool {
        true
    }

    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn step_edit(&self, offset: i64) -> Edit {
        Choice::adjusted(self, offset)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        KeyOutcome::OpenDialog(Choice::entered(self, &row.label))
    }

    fn value_to_store(&self, edit: &Edit) -> Option<Option<Data>> {
        let Edit::Choice(chosen) = edit else {
            return plain_value_to_store(edit);
        };
        let is_first = self.choices.first() == Some(chosen);
        Some((!is_first).then(|| Data::text(chosen)))
    }

    fn choices(&self) -> Vec<String> {
        self.choices.clone()
    }

    fn is_unset_choice(&self, chosen: &str) -> bool {
        self.leaves_out.as_deref() == Some(chosen)
    }

    fn choice_labels(&self) -> Vec<String> {
        self.names.clone().unwrap_or_default()
    }

    fn set_choice_labels(&mut self, names: Vec<String>) {
        self.names = Some(names);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice_of(choices: &[&str], current: &str) -> Choice {
        Choice {
            choices: choices.iter().map(|each| each.to_string()).collect(),
            current: current.to_string(),
            leaves_out: None,
            names: None,
            picked: None,
        }
    }

    #[test]
    fn only_the_choice_named_for_it_leaves_the_setting_out() {
        let none = "(none)";
        let piano = "piano";
        let choice = Choice {
            leaves_out: Some(none.to_string()),
            ..choice_of(&[none, piano], piano)
        };
        assert!(choice.is_unset_choice(none));
        assert!(!choice.is_unset_choice(piano));
        assert!(!choice_of(&[none, piano], piano).is_unset_choice(none));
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
        let Question::Choice {
            picks, opens_on, ..
        } = choice.entered(title)
        else {
            panic!("ENTER opens a picker");
        };
        let second_place = 1;
        let shown: Vec<String> = picks.into_iter().map(|pick| pick.shown).collect();
        assert_eq!(shown, names);
        assert_eq!(opens_on, second_place);
    }
}
