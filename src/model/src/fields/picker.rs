// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice field's picker, worked out from the row's facts for every front end: the choices it lists in order, each
//! with the key it stores, the one it opens on, and the choice a step of `[` or `]` moves to.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::objects::naming::name_order;

/// A choice a picker lists: its name, the text beside it where it has one, and the heading it stands under where the
/// picker's choices stand in groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerChoice {
    pub name: String,
    pub description: Option<String>,
    pub heading: Option<&'static str>,
}

impl PickerChoice {
    /// A choice by its name alone.
    pub fn from_name(name: String) -> PickerChoice {
        PickerChoice { name, description: None, heading: None }
    }
}

/// A choice field's picker: its choices in order, the place of the one it opens on, and the key each stores, none for
/// one that leaves the setting out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldPicker {
    pub choices: Vec<PickerChoice>,
    pub current: usize,
    pub keys: Vec<Option<String>>,
}

impl FieldPicker {
    /// A row's picker: a field that gives its setting back to the level above lists that choice first, then every
    /// choice; any other lists its word for none first where it has one, then the value from above marked with where it
    /// comes from, then each choice, the value from above not listed twice unless the object holds it. Each choice
    /// shows by its name with the text beside it, an empty text none; the picker opens on the object's own choice, else on its first, or on
    /// what the object plays where nothing is listed before the choices.
    pub fn of(row: &ResolvedRow) -> FieldPicker {
        let choice = |name: String, description: Option<String>| PickerChoice {
            description,
            ..PickerChoice::from_name(name)
        };
        let mut choices = Vec::new();
        let own = row.own.choice_key();
        let above =
            row.inherited.as_ref().and_then(|(source, value)| Some((*source, value.choice_key()?)));
        match row.picker.reset {
            Some(reset) => {
                let described = Some(reset.description).filter(|text| !text.is_empty());
                choices.push(choice(reset.label.to_string(), described.map(str::to_string)));
            }
            None => {
                if let Some(none) = row.picker.none_label {
                    choices.push(choice(none.to_string(), None));
                }
                if let Some((source, key)) = &above {
                    let text = row.value_label(key).unwrap_or_else(|| key.clone());
                    let marked = named(source.template(), &[(fill::VALUE, text.as_str().into())]);
                    choices.push(choice(marked, None));
                }
            }
        }
        // Left out with nothing above and no choice for none, the picker opens on what the object then plays.
        let plays = row.default.as_ref().unwrap_or(&row.effective).choice_key();
        let opens_on = own.clone().or(plays.filter(|_| choices.is_empty()));
        let mut current = None;
        let mut listed_keys = Vec::new();
        // A row of names lists them in name order, as every picker of names does, unless they have an order of their own.
        let mut listed: Vec<_> = row.choices.iter().flatten().enumerate().collect();
        if row.control == ControlKind::Picked && row.picker.order == PickerOrder::ByName {
            listed.sort_by_key(|(_, choice)| name_order(&choice.label));
        }
        for (place, offered) in listed {
            let key = offered.value.choice_key();
            let is_above = above.as_ref().is_some_and(|(_, above)| Some(above) == key.as_ref());
            if row.picker.reset.is_none() && is_above && own != key {
                continue;
            }
            if opens_on.is_some() && opens_on == key {
                current = Some(choices.len());
            }
            let detail =
                row.choice_details.as_ref().and_then(|details| details.get(place).cloned());
            let detail = detail.filter(|text| !text.is_empty());
            let described =
                key.as_deref().and_then(|key| row.picker.descriptions.and_then(|text| text(key)));
            let named = choice(offered.label.clone(), detail.or(described.map(str::to_string)));
            choices.push(PickerChoice { heading: offered.heading, ..named });
            listed_keys.push(key);
        }
        // Every choice listed before the row's own stands for the setting left out.
        let mut keys = vec![None; choices.len() - listed_keys.len()];
        keys.extend(listed_keys);
        FieldPicker { choices, current: current.unwrap_or_default(), keys }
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
