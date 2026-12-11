// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a setting's value is: a kind takes the value from a set's data, checking it against its own limits and refusing
//! it in its key's wording, writes it back, turns it into the plain value a front end shows and takes, and says what a
//! page offers and how it is drawn. Each kind is written once for every setting of its kind.

use crate::data::Data;
use crate::editing::allowed::Offered;
use crate::editing::control::Control;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;

pub trait Kind: Copy + 'static {
    /// The typed value a caller gets and gives.
    type Value: Clone + PartialEq + 'static;
    /// What a static key can hold as the value its setting starts on.
    type Start: Copy + 'static;

    fn started(&self, start: Self::Start) -> Self::Value;

    /// What plays where the key names no start: zero, off, or the first of a set.
    fn unset(&self) -> Self::Value;

    /// The value some data gives, where the kind takes it; otherwise its refusal in the key's wording.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Self::Value, Refused>;

    fn written(&self, value: &Self::Value) -> Data;

    fn to_plain(&self, value: &Self::Value) -> Plain;

    /// The value a plain value stands for; None where it is of another kind.
    fn value_of(&self, plain: &Plain) -> Option<Self::Value>;

    fn offered(&self) -> Offered;

    /// The control that suits the kind where its key names none.
    fn control(&self) -> Control;
}
