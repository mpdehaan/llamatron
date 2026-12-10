// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a setting's value is: a kind reads the value from a set's data, writes it back, turns it into the plain value a
//! front end shows and takes, checks it against its own limits, and says what a page offers and how it is drawn. Each
//! kind is written once for every setting of its kind.

use crate::data::Data;
use crate::editing::allowed::Allowed;
use crate::editing::control::Control;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refusal;

pub trait Kind: Copy + 'static {
    /// The typed value a caller gets and gives.
    type Value: Clone + PartialEq + 'static;
    /// What a static key can hold as the value its setting starts on.
    type Start: Copy + 'static;

    fn started(&self, start: Self::Start) -> Self::Value;

    /// What plays where the key names no start: zero, off, or the first of a set.
    fn unset(&self) -> Self::Value;

    /// The value some data gives; None where the data gives another kind of value.
    fn read(&self, data: &Data) -> Option<Self::Value>;

    fn written(&self, value: &Self::Value) -> Data;

    fn to_plain(&self, value: &Self::Value) -> Plain;

    /// The value a plain value stands for; None where it is of another kind.
    fn value_of(&self, plain: &Plain) -> Option<Self::Value>;

    /// Nothing where the kind takes the value; otherwise its refusal, naming the setting.
    fn checked(&self, name: &str, value: &Self::Value) -> Result<(), Refusal>;

    fn allowed<O>(&self) -> Allowed<O, ()>;

    /// The control that suits the kind where its key names none.
    fn control(&self) -> Control;
}
