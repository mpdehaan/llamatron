// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a setting's value comes from when an object leaves the setting out, and the value it then takes, worked out
//! from the object and what surrounds it.

use llamatron_strings::{legends, marks};

use crate::editing::plain::PlainValue;

/// The object a setting left out takes its value from: one of the set's, or one of the song wizard's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InheritedFrom {
    Pattern,
    Instrument,
    Scene,
    Song,
    Set,
    Subgenre,
    Arc,
    Energy,
    Type,
}

impl InheritedFrom {
    /// The template a value from here is shown by, such as A Minor (from scene).
    pub fn template(self) -> &'static str {
        match self {
            InheritedFrom::Arc => marks::MSG_FROM_ARC_SHOWN,
            InheritedFrom::Energy => marks::MSG_FROM_ENERGY_SHOWN,
            InheritedFrom::Type => marks::MSG_FROM_TYPE_SHOWN,
            InheritedFrom::Pattern => marks::MSG_FROM_PATTERN_SHOWN,
            InheritedFrom::Instrument => marks::MSG_FROM_INSTRUMENT_SHOWN,
            InheritedFrom::Scene => marks::MSG_FROM_SCENE_SHOWN,
            InheritedFrom::Song => marks::MSG_FROM_SONG_VALUE_SHOWN,
            InheritedFrom::Set => marks::MSG_FROM_SET_SHOWN,
            InheritedFrom::Subgenre => marks::MSG_FROM_SUBGENRE_SHOWN,
        }
    }

    /// What Bksp brings back, as its legend says: the value from here.
    pub fn legend(self) -> &'static str {
        match self {
            InheritedFrom::Arc => legends::MSG_FROM_ARC_WHAT,
            InheritedFrom::Energy => legends::MSG_FROM_ENERGY_WHAT,
            InheritedFrom::Type => legends::MSG_FROM_TYPE_WHAT,
            InheritedFrom::Pattern => legends::MSG_FROM_PATTERN_WHAT,
            InheritedFrom::Instrument => legends::MSG_FROM_INSTRUMENT_WHAT,
            InheritedFrom::Scene => legends::MSG_FROM_SCENE_WHAT,
            InheritedFrom::Song => legends::MSG_FROM_SONG_WHAT,
            InheritedFrom::Set => legends::MSG_FROM_SET_WHAT,
            InheritedFrom::Subgenre => legends::MSG_FROM_SUBGENRE_WHAT,
        }
    }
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
