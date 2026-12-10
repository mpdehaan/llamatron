// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The values a setting allows, as the object says them: any text, yes or no, a range of whole numbers, or one of a
//! list of choices. A range or a list may depend on the object, and on the context it stands in (the set whose scales
//! a scene's Scale may name), so each is a function the object gives.

use std::ops::RangeInclusive;

use crate::editing::plain::Plain;

/// One choice of a setting: the value stored, and the text a person sees for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: Plain,
    pub shown: String,
}

/// The values a setting allows, for an object standing in a context.
pub enum Allowed<O, C> {
    Text,
    YesOrNo,
    Range(fn(&O, &C) -> RangeInclusive<i64>),
    /// The whole numbers from one bound to another, the same wherever the object stands.
    Between(i64, i64),
    OneOf(fn(&O, &C) -> Vec<Choice>),
    /// One of a list of choices that is the same whatever the object holds, such as a part's waves.
    Listed(Vec<Choice>),
}

/// What a kind of setting offers, the same wherever its object stands: any text, yes or no, the whole numbers between
/// two bounds, or one of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offered {
    Text,
    YesOrNo,
    Between(i64, i64),
    Listed(Vec<Choice>),
}

impl<O, C> From<Offered> for Allowed<O, C> {
    fn from(offered: Offered) -> Allowed<O, C> {
        match offered {
            Offered::Text => Allowed::Text,
            Offered::YesOrNo => Allowed::YesOrNo,
            Offered::Between(lowest, highest) => Allowed::Between(lowest, highest),
            Offered::Listed(choices) => Allowed::Listed(choices),
        }
    }
}

impl<O, C> Allowed<O, C> {
    /// The whole numbers allowed, where the setting is a range.
    pub fn range(&self, object: &O, context: &C) -> Option<RangeInclusive<i64>> {
        match self {
            Allowed::Range(range) => Some(range(object, context)),
            Allowed::Between(lowest, highest) => Some(*lowest..=*highest),
            _ => None,
        }
    }

    /// Whether the setting is one of a list of choices, which may be empty where it stands.
    pub fn is_one_of(&self) -> bool {
        matches!(self, Allowed::OneOf(_) | Allowed::Listed(_))
    }

    /// The choices offered, in their order, where the setting is one of a list.
    pub fn choices(&self, object: &O, context: &C) -> Vec<Choice> {
        match self {
            Allowed::OneOf(choices) => choices(object, context),
            Allowed::Listed(choices) => choices.clone(),
            _ => Vec::new(),
        }
    }
}
