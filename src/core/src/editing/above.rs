// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a setting's value comes from when an object leaves the setting out, and the value it then takes, worked out
//! from the object and what surrounds it.

use crate::editing::plain::PlainValue;

/// The object a setting left out takes its value from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InheritedFrom {
    Pattern,
    Instrument,
    Scene,
    Song,
    Set,
}

/// A setting's value from above: where it comes from, and the value there.
pub struct InheritedValue<O, C> {
    pub source: InheritedFrom,
    pub value: fn(&O, &C) -> PlainValue,
}

impl<O, C> InheritedValue<O, C> {
    /// The value the setting takes from above, for an object where it stands.
    pub fn value_for(&self, object: &O, context: &C) -> PlainValue {
        (self.value)(object, context)
    }
}
