// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field with a fixed list of choices.

use llamatron_core::data::Data;

use crate::fields::controls::{plain_value_to_store, FieldControl};
use crate::fields::field::{stepped, Edit, EnterAction, Field};
use crate::fields::question::{KeyOutcome, Question};
use crate::prelude::*;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// `leaves_out` is the choice that removes the setting. `names` is the text shown in the picker.
/// The picker opens on `picked`, or else on `current`. The `unavailable` choices are dim in the
/// picker, and stepping passes over them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChoiceControl {
    pub(crate) choices: Vec<String>,
    pub(crate) current: String,
    pub(crate) unavailable: Vec<String>,
    pub(crate) leaves_out: Option<String>,
    pub(crate) names: Option<Vec<String>>,
    pub(crate) picked: Option<String>,
}

impl ChoiceControl {
    pub(crate) fn step(&self, offset: i64) -> Edit {
        let mut available = self.choices.clone();
        available.retain(|choice| *choice == self.current || !self.unavailable.contains(choice));
        Edit::Choice(stepped(&available, &self.current, offset))
    }

    pub(crate) fn question(&self, title: &str) -> Question {
        let opens_on = self.picked.as_deref().unwrap_or(&self.current);
        let options = self.names.clone().unwrap_or_else(|| self.choices.clone());
        Question::choice_starting_at(title, options, self.choices.clone(), opens_on)
            .without(&self.unavailable)
    }
}

impl Widget for ChoiceControl {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.current).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.current).draw(width, map)
    }
}

impl FieldControl for ChoiceControl {
    fn is_steppable(&self) -> bool {
        true
    }

    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn step_edit(&self, offset: i64) -> Edit {
        ChoiceControl::step(self, offset)
    }

    fn enter(&self) -> Option<EnterAction> {
        Some(EnterAction::OpensPicker)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        KeyOutcome::OpenDialog(ChoiceControl::question(self, &row.label))
    }

    fn value_to_store(&self, edit: &Edit) -> Option<Option<Data>> {
        let Edit::Choice(chosen) = edit else {
            return plain_value_to_store(edit);
        };
        let is_first = self.choices.first() == Some(chosen);
        Some((!is_first).then(|| Data::text(chosen)))
    }

    #[cfg(test)]
    fn choices(&self) -> Vec<String> {
        self.choices.clone()
    }

    fn is_unset_choice(&self, chosen: &str) -> bool {
        self.leaves_out.as_deref() == Some(chosen)
    }

    fn choice_labels(&self) -> Vec<String> {
        self.names.clone().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice_of(choices: &[&str], current: &str) -> ChoiceControl {
        ChoiceControl {
            choices: choices.iter().map(|each| each.to_string()).collect(),
            current: current.to_string(),
            unavailable: Vec::new(),
            leaves_out: None,
            names: None,
            picked: None,
        }
    }

    #[test]
    fn only_the_choice_named_for_it_leaves_the_setting_out() {
        let none = "(none)";
        let piano = "piano";
        let choice = ChoiceControl {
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
        assert_eq!(choice.step(up), Edit::Choice(last.to_string()));
        assert_eq!(choice.step(down), Edit::Choice(first.to_string()));
        let at_last = choice_of(&[first, middle, last], last);
        assert_eq!(at_last.step(up), Edit::Choice(last.to_string()));
    }

    #[test]
    fn an_unavailable_choice_is_stepped_over() {
        let first = "1/16";
        let middle = "1/8";
        let last = "1/4";
        let choice = ChoiceControl {
            unavailable: vec![middle.to_string()],
            ..choice_of(&[first, middle, last], first)
        };
        let up = 1;
        assert_eq!(choice.step(up), Edit::Choice(last.to_string()));
    }

    #[test]
    fn enter_opens_the_picker_on_the_choice_picked_with_its_names() {
        let title = "Step size";
        let first = "1/16";
        let second = "1/8";
        let first_name = "sixteenth";
        let second_name = "eighth";
        let names = vec![first_name.to_string(), second_name.to_string()];
        let choice = ChoiceControl {
            names: Some(names.clone()),
            picked: Some(second.to_string()),
            ..choice_of(&[first, second], first)
        };
        let Question::Choice { picks, opens_on, .. } = choice.question(title) else {
            panic!("ENTER opens a picker");
        };
        let second_place = 1;
        let shown: Vec<String> = picks.into_iter().map(|pick| pick.shown).collect();
        assert_eq!(shown, names);
        assert_eq!(opens_on, second_place);
    }
}
