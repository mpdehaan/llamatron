// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a setting's value is: a kind takes the value from a set's data, checking it against its own limits and refusing
//! it in its setting's wording, writes it back, turns it into the plain value a front end shows and takes, and says what a
//! page offers and how it is drawn. Each kind is written once for every setting of its kind.

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::picker::PickerOrder;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};

pub trait ValueKind: Copy + 'static {
    /// The typed value a caller gets and gives.
    type Value: Clone + PartialEq + 'static;
    /// What a static setting declaration can hold as its default.
    type Default: Copy + 'static;

    fn default_value(&self, default: Self::Default) -> Self::Value;

    /// What plays where the setting names no default: zero, off, or the first of a set.
    fn kind_default(&self) -> Self::Value;

    /// The value some data gives, where the kind takes it; otherwise its refusal in the setting's wording.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Self::Value, NearestValueError>;

    fn written(&self, value: &Self::Value) -> Data;

    fn to_plain(&self, value: &Self::Value) -> PlainValue;

    /// The value a plain value stands for; None where it is of another kind.
    fn value_of(&self, plain: &PlainValue) -> Option<Self::Value>;

    fn offered(&self) -> KindValues;

    /// The choices a page offers around the value an object stores, such as a list of plain times with the one stored
    /// among them where they lack it; None for a kind whose choices are what it offers.
    fn offered_around(&self) -> Option<fn(&PlainValue) -> Vec<LabeledChoice>> {
        None
    }

    /// What follows the setting's word in each word an object's data saves the value under, in order: the setting's
    /// own word alone for most kinds; for a kind saved under several words, its store gathers their data, in this
    /// order, into a list.
    fn saved_suffixes(&self) -> &'static [&'static str] {
        &[""]
    }

    /// The order a picker lists what the kind offers in.
    fn order(&self) -> PickerOrder {
        PickerOrder::AsOffered
    }

    /// The control that suits the kind where its setting names none.
    fn control(&self) -> ControlKind;

    /// The value a person's typed text stands for, a number past the kind's limits taking the nearest; refused where
    /// the text is none, or the kind is never typed, since a page offers it otherwise.
    fn typed(&self, _text: &str) -> Result<Self::Value, ValueError> {
        Err(ValueError::wrong_kind())
    }
}

/// A kind that takes every value of its type, so storing one of its values is never refused.
pub trait TakesEveryValue: ValueKind {}
