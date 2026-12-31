// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice field's picker, worked out from the row's facts for every front end: the choices it lists in order, each
//! with the key it stores, the one it opens on, and the choice a step of `[` or `]` moves to.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::picker::{PickerOrder, ResetChoice};
use llamatron_core::editing::plain::PlainValue;

use crate::fields::shown_rows::left_out_choice_name;
use crate::objects::naming::name_order;

/// A choice a picker lists: its name, the text beside it where it has one, the heading it stands under where the
/// picker's choices stand in groups, the text under the list while the cursor is on it, and whether it can be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerChoice {
    pub name: String,
    pub description: Option<String>,
    pub heading: Option<&'static str>,
    pub footnote: Option<String>,
    pub is_available: bool,
}

impl PickerChoice {
    /// A choice by its name alone.
    pub fn from_name(name: String) -> PickerChoice {
        PickerChoice { name, description: None, heading: None, footnote: None, is_available: true }
    }
}

/// A choice field's picker: the title over its list where it has one, its choices in order, the place of the one it
/// opens on, the key each stores, none for one that leaves the setting out, and where the setting left out takes its
/// value from, where that is from above.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldPicker {
    pub title: Option<String>,
    pub choices: Vec<PickerChoice>,
    pub current: usize,
    pub keys: Vec<Option<String>>,
    pub above: Option<InheritedFrom>,
}

/// A choice as a picker lists it: the key it stores, none for no value, and whether it leaves the setting out.
struct ListedChoice {
    key: Option<String>,
    leaves_out: bool,
    choice: PickerChoice,
}

impl ListedChoice {
    /// A choice that leaves the setting out.
    fn leaving_out(choice: PickerChoice) -> ListedChoice {
        ListedChoice { key: None, leaves_out: true, choice }
    }
}

/// A row's facts read as its picker lists them.
struct PickedFrom<'r>(&'r ResolvedRow);

impl PickedFrom<'_> {
    /// One of the row's choices, by its place among them: its name with the text beside it, an empty text none, the
    /// text under the list for it, and whether it can be taken.
    fn offered_choice(&self, place: usize, offered: &LabeledChoice) -> PickerChoice {
        let row = self.0;
        let at_place = |texts: &Option<Vec<String>>| {
            texts.as_ref()?.get(place).cloned().filter(|text| !text.is_empty())
        };
        let key = offered.value.choice_key();
        let described = || row.picker.descriptions?(key.as_deref()?).map(str::to_string);
        PickerChoice {
            name: offered.label.clone(),
            description: at_place(&row.choice_details).or_else(described),
            heading: offered.heading,
            footnote: at_place(&row.footnotes),
            is_available: !row.unavailable.contains(&offered.value),
        }
    }

    /// The value from above; None where nothing above gives one, and where the picker has a choice that gives the
    /// setting back.
    fn key_above(&self) -> Option<String> {
        self.0.inherited.as_ref().filter(|_| self.0.picker.reset.is_none())?.1.choice_key()
    }

    /// One of the row's choices as the value from above: marked with where it comes from, after the text the object gives
    /// beside it where it gives one; None where a value from there is shown alone.
    fn marked_as_above(&self, listed: &PickerChoice) -> Option<PickerChoice> {
        let (source, _) = self.0.inherited.as_ref()?;
        let detail = listed.description.as_ref().filter(|_| self.0.choice_details.is_some());
        let (name, description) = match detail {
            Some(detail) => (listed.name.clone(), Some(source.marked(detail)?)),
            None => (source.marked(&listed.name)?, None),
        };
        Some(PickerChoice { name, description, ..listed.clone() })
    }

    /// The choices listed before those the row offers, each leaving the setting out: the one that gives it back to the
    /// level above; else its word for none, where it has one, and the value from above, where it is none of the row's.
    fn first_choices(&self) -> Vec<PickerChoice> {
        let text = self.0.picker;
        if let Some(reset) = text.reset {
            let name = match reset {
                ResetChoice::ToAbove => left_out_choice_name(self.0),
                ResetChoice::Labeled(label) => label.to_string(),
            };
            return vec![PickerChoice::from_name(name)];
        }
        let none = text.none_label.map(|none| PickerChoice::from_name(none.to_string()));
        let offered = self.0.choices.as_deref().unwrap_or_default();
        let is_offered = |key: &String| {
            offered.iter().any(|choice| choice.value.choice_key().as_ref() == Some(key))
        };
        let above = self.key_above().filter(|key| !is_offered(key));
        let above = above.map(PickerChoice::from_name);
        let above = above.map(|listed| self.marked_as_above(&listed).unwrap_or(listed));
        none.into_iter().chain(above).collect()
    }

    /// The choices the row offers, each with its place among them, in the order the row's picker lists them.
    fn ordered_choices(&self) -> Vec<(usize, &LabeledChoice)> {
        let mut offered: Vec<_> = self.0.choices.iter().flatten().enumerate().collect();
        let first = match self.0.picker.order {
            PickerOrder::AsOffered => return offered,
            PickerOrder::ByName => None,
            PickerOrder::ByNameAfter(first) => Some(first.to_string()),
        };
        offered.sort_by_key(|(_, choice)| {
            let is_first = first.is_some() && choice.value.choice_key() == first;
            (!is_first, name_order(&choice.label))
        });
        offered
    }

    /// Each choice the row offers, in its picker's order. The value from above is at its own place, marked, and
    /// leaves the setting out, the choice that stores the same value after it where the object has that value of its own;
    /// a value from above that is shown alone is one choice, whichever of the two the object has.
    fn offered_choices(&self) -> Vec<ListedChoice> {
        let (above, own) = (self.key_above(), self.0.own.choice_key());
        let listed = |(place, offered): (usize, &LabeledChoice)| {
            let (key, choice) = (offered.value.choice_key(), self.offered_choice(place, offered));
            let (is_above, is_own) = (key.is_some() && key == above, key == own);
            let marked = is_above.then(|| self.marked_as_above(&choice)).flatten();
            let stored = ListedChoice { key, leaves_out: false, choice };
            match marked.map(ListedChoice::leaving_out) {
                Some(marked) if is_own => vec![marked, stored],
                Some(marked) => vec![marked],
                None if is_above && !is_own => vec![ListedChoice::leaving_out(stored.choice)],
                None => vec![stored],
            }
        };
        self.ordered_choices().into_iter().flat_map(listed).collect()
    }
}

impl FieldPicker {
    /// A row's picker: a word for none or one that gives the setting back first, then each choice the row offers, the
    /// value from above among them. It opens on the object's own choice, else on the first that leaves the setting out,
    /// or on what the object then plays where none does.
    pub fn of(row: &ResolvedRow) -> FieldPicker {
        let first = PickedFrom(row).first_choices().into_iter().map(ListedChoice::leaving_out);
        let listed: Vec<ListedChoice> = first.chain(PickedFrom(row).offered_choices()).collect();
        let place_of = |key: Option<String>| {
            let is_it = |each: &ListedChoice| each.key == key;
            listed.iter().position(is_it).filter(|_| key.is_some())
        };
        let unset = || listed.iter().position(|each| each.leaves_out);
        let plays = || place_of(row.default.as_ref().unwrap_or(&row.effective).choice_key());
        let current = place_of(row.own.choice_key()).or_else(unset).or_else(plays);
        FieldPicker {
            title: row.list_title.clone(),
            current: current.unwrap_or_default(),
            keys: listed.iter().map(|each| each.key.clone()).collect(),
            choices: listed.into_iter().map(|each| each.choice).collect(),
            above: row.inherited.as_ref().map(|(source, _)| *source),
        }
    }

    /// Every text the field can show: each choice's name, and each choice a value is stored for as it reads where the
    /// value from above is that one.
    pub fn shown_texts(&self) -> impl Iterator<Item = String> + '_ {
        let stored = self.choices.iter().zip(&self.keys).filter(|(_, key)| key.is_some());
        let from_above = stored.filter_map(|(choice, _)| self.above?.marked(&choice.name));
        self.choices.iter().map(|choice| choice.name.clone()).chain(from_above)
    }

    /// The key of the choice some steps move to from the one the picker opens on, in its order, past the choices that
    /// cannot be taken, going round from either end to the other, as every row of choices does, except a gauge's, which
    /// stops at its ends: None for a step out from one.
    pub fn stepped_key(&self, row: &ResolvedRow, by: i64) -> Option<Option<String>> {
        let is_taken = |key: &Option<String>| {
            let mut unavailable = row.unavailable.iter().filter_map(PlainValue::choice_key);
            key.as_ref().is_none_or(|key| !unavailable.any(|each| each == *key))
        };
        let places: Vec<usize> = (0..self.keys.len())
            .filter(|at| *at == self.current || is_taken(&self.keys[*at]))
            .collect();
        let at = places.iter().position(|place| *place == self.current)? as i64;
        let count = places.len() as i64;
        let moved = match row.gauge() {
            Some(_) => (at + by).clamp(0, count - 1),
            None => (at + by).rem_euclid(count),
        };
        if row.gauge().is_some() && moved == at {
            return None;
        }
        self.keys.get(*places.get(usize::try_from(moved).ok()?)?).cloned()
    }
}
