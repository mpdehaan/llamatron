// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The values a setting allows, as the object says them: any text, yes or no, a range of whole numbers, or one of a
//! list of choices. A range or a list may depend on the object, and on the context it stands in (the set whose scales
//! a scene's Scale may name), so each is a function the object gives.

use std::ops::RangeInclusive;

use llamatron_strings::ValueText;

use crate::editing::plain::PlainValue;

/// One choice of a setting: the value stored, the text a person sees for it, the shorter text a narrow cell shows for it,
/// where it has one, and the heading a picker lists it under, where its choices stand in groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabeledChoice {
    pub value: PlainValue,
    pub label: String,
    pub(crate) short: Option<String>,
    /// The number and the unit its text is made of, where it is a measured value, such as a length in bars.
    pub(crate) measured: Option<ValueText>,
    pub heading: Option<&'static str>,
}

impl LabeledChoice {
    /// A value, shown by its name.
    pub fn of(value: PlainValue, label: String) -> LabeledChoice {
        LabeledChoice { value, label, short: None, measured: None, heading: None }
    }

    /// A measured value, shown by its number and its unit.
    pub fn from_measured(value: PlainValue, text: ValueText) -> LabeledChoice {
        let label = text.whole();
        LabeledChoice { measured: Some(text), ..LabeledChoice::of(value, label) }
    }

    /// A word, shown by its name.
    pub fn word(word: &str, label: String) -> LabeledChoice {
        LabeledChoice::of(PlainValue::Text(word.to_string()), label)
    }

    /// The choice, shown by a shorter name in a narrow cell, such as a mark.
    pub fn with_short(self, short: String) -> LabeledChoice {
        LabeledChoice { short: Some(short), ..self }
    }

    /// The choice, listed by a picker under a heading where it has one, such as a single drum under Kick.
    pub fn under(self, heading: Option<&'static str>) -> LabeledChoice {
        LabeledChoice { heading, ..self }
    }
}

/// The values a setting allows, for an object standing in a context.
pub enum AllowedValues<O, C> {
    Text,
    YesOrNo,
    Range(fn(&O, &C) -> RangeInclusive<i64>),
    /// The whole numbers from one bound to another, the same wherever the object stands.
    Between(i64, i64),
    OneOf(fn(&O, &C) -> Vec<LabeledChoice>),
    /// One of a list of choices that is the same whatever the object holds, such as a part's waves.
    Listed(Vec<LabeledChoice>),
}

/// What a kind of setting offers, the same wherever its object stands: any text, yes or no, the whole numbers between
/// two bounds, or one of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KindValues {
    Text,
    YesOrNo,
    Between(i64, i64),
    Listed(Vec<LabeledChoice>),
}

impl<O, C> From<KindValues> for AllowedValues<O, C> {
    fn from(offered: KindValues) -> AllowedValues<O, C> {
        match offered {
            KindValues::Text => AllowedValues::Text,
            KindValues::YesOrNo => AllowedValues::YesOrNo,
            KindValues::Between(lowest, highest) => AllowedValues::Between(lowest, highest),
            KindValues::Listed(choices) => AllowedValues::Listed(choices),
        }
    }
}

impl<O, C> AllowedValues<O, C> {
    /// The whole numbers allowed, where the setting is a range.
    pub(crate) fn range(&self, object: &O, context: &C) -> Option<RangeInclusive<i64>> {
        match self {
            AllowedValues::Range(range) => Some(range(object, context)),
            AllowedValues::Between(lowest, highest) => Some(*lowest..=*highest),
            _ => None,
        }
    }

    /// Whether the setting is one of a list of choices, which may be empty where it stands.
    pub(crate) fn is_one_of(&self) -> bool {
        matches!(self, AllowedValues::OneOf(_) | AllowedValues::Listed(_))
    }

    /// The choices offered, in their order, where the setting is one of a list.
    pub fn choices(&self, object: &O, context: &C) -> Vec<LabeledChoice> {
        match self {
            AllowedValues::OneOf(choices) => choices(object, context),
            AllowedValues::Listed(choices) => choices.clone(),
            _ => Vec::new(),
        }
    }
}
