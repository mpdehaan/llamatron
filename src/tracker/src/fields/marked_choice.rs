// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice whose value comes from above until a person chooses: its first entry gives the field back, marked with what
//! it gives, such as `E (from subgenre)`, and that value is not listed a second time.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;

use crate::fields::field::{ChoiceField, Clearing, Edit, Field};
use crate::fields::pickers::FROM_ABOVE;
use crate::widgets::controls::from_above::InheritedLabel;

/// The field's label, the value from above and its name, the value a person chose, and every value with its name,
/// in their order. The value from above is left out of the rest unless a person chose it.
pub(crate) struct MarkedChoice<'a> {
    pub(crate) label: &'a str,
    pub(crate) above: InheritedFrom,
    pub(crate) given: String,
    pub(crate) given_name: String,
    pub(crate) chosen: Option<String>,
    pub(crate) values: Vec<(String, String)>,
}

impl<'a> MarkedChoice<'a> {
    /// The choice of a word an object's row takes from above where the object leaves it out, each word shown by its
    /// name; None for a row with no word from above.
    pub(crate) fn of_row(facts: &ResolvedRow) -> Option<MarkedChoice<'_>> {
        let (above, PlainValue::Text(given)) = facts.above.clone()? else {
            return None;
        };
        let name = |word: &str| facts.shown_name(word).unwrap_or_else(|| word.to_string());
        let words = facts.choice_values().unwrap_or_default();
        let chosen = match &facts.own {
            PlainValue::Text(chosen) => Some(chosen.clone()),
            _ => None,
        };
        Some(MarkedChoice {
            label: facts.label,
            above,
            given_name: name(&given),
            given,
            chosen,
            values: words.iter().map(|word| (word.clone(), name(word))).collect(),
        })
    }

    /// The choice of a setting's value among a closed set's values offered, each shown by its word: the value from
    /// above, and the value a person chose where one was.
    pub(crate) fn of_set<W: ClosedSet>(
        setting: &'a SettingDeclaration<ChoiceKind<W>>,
        above: InheritedFrom,
        (given, chosen): (W, Option<W>),
        offered: &[W],
    ) -> MarkedChoice<'a> {
        let named = |value: &W| (value.word().to_string(), value.word().to_string());
        MarkedChoice {
            label: setting.label(),
            above,
            given: given.word().to_string(),
            given_name: given.word().to_string(),
            chosen: chosen.map(|value| value.word().to_string()),
            values: offered.iter().map(named).collect(),
        }
    }

    /// The field, each value a person picks or clears handed to a writer: the value picked, or None to give the
    /// field back to the level above.
    pub(crate) fn writing<W: ClosedSet>(
        self,
        write: impl Fn(Option<W>) + Clone + 'static,
    ) -> Field {
        let cleared = write.clone();
        self.field()
            .on_change(move |_, edit| {
                if let Edit::Choice(chosen) = edit {
                    write(W::from_word(chosen));
                }
            })
            .on_clear(move |_| cleared(None))
    }

    pub(crate) fn field(self) -> Field {
        let mut values = vec![FROM_ABOVE.to_string()];
        let mut names = vec![InheritedLabel { value: &self.given_name, above: self.above }.shown()];
        for (value, name) in self.values {
            if value == self.given && self.chosen.as_deref() != Some(&self.given) {
                continue;
            }
            values.push(value);
            names.push(name);
        }
        let shown = match &self.chosen {
            Some(chosen) => name_of(&values, &names, chosen),
            None => names[0].clone(),
        };
        let field = Field::choice(ChoiceField {
            label: self.label,
            choices: values,
            names: Some(names),
            current: self.chosen.as_deref().unwrap_or(FROM_ABOVE),
            shown: Some(shown),
            leaves_out: Some(FROM_ABOVE),
            ..ChoiceField::default()
        });
        match self.chosen {
            Some(_) => field.with_clear(Clearing::Reset),
            None => field,
        }
    }
}

/// The name a value is shown by, or the value itself.
fn name_of(values: &[String], names: &[String], value: &str) -> String {
    let place = values.iter().position(|each| each == value);
    place.and_then(|place| names.get(place)).map_or(value.to_string(), String::clone)
}
