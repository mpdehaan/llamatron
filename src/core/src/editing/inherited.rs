// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a setting's value comes from when an object leaves the setting out, and the value it then takes, worked out
//! from the object and what surrounds it.

use llamatron_strings::{fill, marks, named};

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
    EnergyCurve,
    Energy,
    Type,
}

impl InheritedFrom {
    /// Where a value comes from as a page shows it apart from the value, such as "(from scene)".
    pub fn source_text(self) -> String {
        named(self.template(), &[(fill::VALUE, "".into())]).trim().to_string()
    }

    /// The template a value from here is shown by, such as A Minor (from scene).
    pub fn template(self) -> &'static str {
        match self {
            InheritedFrom::EnergyCurve => marks::MSG_FROM_ENERGY_CURVE_SHOWN,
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
}

/// A setting's value from above: where it comes from, and the value there.
pub(crate) struct InheritedValue<O, C> {
    pub(crate) source: InheritedFrom,
    pub(crate) value: fn(&O, &C) -> PlainValue,
}

impl<O, C> InheritedValue<O, C> {
    /// The value the setting takes from above, for an object where it stands.
    pub(crate) fn value_for(&self, object: &O, context: &C) -> PlainValue {
        (self.value)(object, context)
    }
}
