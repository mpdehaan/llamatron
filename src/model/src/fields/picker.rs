// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice field's picker, worked out from the row's facts for every front end: the choices it lists in order, each
//! with the key it stores, the one it opens on, and the choice a step of `[` or `]` moves to.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;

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
/// opens on, and the key each stores, none for one that leaves the setting out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldPicker {
    pub title: Option<String>,
    pub choices: Vec<PickerChoice>,
    pub current: usize,
    pub keys: Vec<Option<String>>,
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

    /// The key of the value from above; None where nothing above gives one of the row's choices.
    fn key_above(&self) -> Option<String> {
        self.0.inherited.as_ref()?.1.choice_key()
    }

    /// The value from above marked with where it comes from, after the text the object gives beside it where it gives
    /// one.
    fn choice_above(&self) -> Option<PickerChoice> {
        let (source, key) = (self.0.inherited.as_ref()?.0, self.key_above()?);
        let choices = self.0.choices.as_deref().unwrap_or_default();
        let is_above = |choice: &LabeledChoice| choice.value.choice_key().as_ref() == Some(&key);
        let Some(place) = choices.iter().position(is_above) else {
            return Some(PickerChoice::from_name(source.marked(&key)));
        };
        let listed = self.offered_choice(place, &choices[place]);
        let detail = listed.description.filter(|_| self.0.choice_details.is_some());
        let (name, description) = match detail {
            Some(detail) => (listed.name, Some(source.marked(&detail))),
            None => (source.marked(&listed.name), None),
        };
        Some(PickerChoice { name, description, heading: None, ..listed })
    }

    /// The choices that leave the setting out: the one that gives it back to the level above; else its word for none,
    /// where it has one, and the value from above, where there is one.
    fn unset_choices(&self) -> Vec<PickerChoice> {
        let text = self.0.picker;
        if let Some(reset) = text.reset {
            let described = Some(reset.description).filter(|text| !text.is_empty());
            let description = described.map(str::to_string);
            return vec![PickerChoice {
                description,
                ..PickerChoice::from_name(reset.label.to_string())
            }];
        }
        let none = text.none_label.map(|none| PickerChoice::from_name(none.to_string()));
        none.into_iter().chain(self.choice_above()).collect()
    }

    /// Each choice the row offers with the key it stores, names in name order unless they have an order of their own,
    /// the value from above not listed twice unless the object holds it.
    fn offered_choices(&self) -> Vec<(Option<String>, PickerChoice)> {
        let row = self.0;
        let above = self.key_above().filter(|_| row.picker.reset.is_none());
        let own = row.own.choice_key();
        let is_listed = |key: &Option<String>| *key == own || key.is_none() || *key != above;
        let mut offered: Vec<_> = row.choices.iter().flatten().enumerate().collect();
        if row.control == ControlKind::Picked && row.picker.order == PickerOrder::ByName {
            offered.sort_by_key(|(_, choice)| name_order(&choice.label));
        }
        let listed = offered
            .into_iter()
            .map(|(place, choice)| (choice.value.choice_key(), self.offered_choice(place, choice)));
        listed.filter(|(key, _)| is_listed(key)).collect()
    }
}

impl FieldPicker {
    /// A row's picker: first the choices that leave the setting out, then each choice the row offers. It opens on the
    /// object's own choice, else on its first, or on what the object then plays where no choice leaves the setting out.
    pub fn of(row: &ResolvedRow) -> FieldPicker {
        let unset = PickedFrom(row).unset_choices();
        let offered = PickedFrom(row).offered_choices();
        let plays = row.default.as_ref().unwrap_or(&row.effective).choice_key();
        let opens_on = row.own.choice_key().or(plays.filter(|_| unset.is_empty()));
        let listed_keys = offered.iter().map(|(key, _)| key.clone());
        let keys: Vec<_> = unset.iter().map(|_| None).chain(listed_keys).collect();
        let current = keys.iter().position(|key| opens_on.is_some() && *key == opens_on);
        let choices = unset.into_iter().chain(offered.into_iter().map(|(_, choice)| choice));
        FieldPicker {
            title: row.list_title.clone(),
            choices: choices.collect(),
            current: current.unwrap_or_default(),
            keys,
        }
    }

    /// The key of the choice a step moves to from the one the picker opens on, in its order, past the choices that
    /// cannot be taken, going round from either end to the other, as every row of choices does, except a gauge's, which
    /// stops at its ends: None for a step past one.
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
            Some(_) if !(0..count).contains(&(at + by)) => return None,
            Some(_) => at + by,
            None => (at + by).rem_euclid(count),
        };
        self.keys.get(*places.get(usize::try_from(moved).ok()?)?).cloned()
    }
}
