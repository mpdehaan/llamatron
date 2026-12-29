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
    /// A clip's first pattern, which gives the clip its name.
    FirstPattern,
    Scene,
    Song,
    Set,
    Subgenre,
    EnergyCurve,
    Energy,
    Type,
    /// Another row of the page, by its label, or the track's instrument, by its type.
    Named(&'static str),
}

impl InheritedFrom {
    /// Where a value comes from as a page shows it apart from the value, such as "(from scene)"; None for a value shown
    /// alone.
    pub fn source_text(self) -> Option<String> {
        Some(self.marked("")?.trim().to_string())
    }

    /// A value from here as a list shows it, such as A Minor (from scene); None for a value shown alone.
    pub fn marked(self, value: &str) -> Option<String> {
        let mut slots = vec![(fill::VALUE, value.into())];
        if let InheritedFrom::Named(label) = self {
            slots.push((fill::LABEL, label.into()));
        }
        Some(named(self.template()?, &slots))
    }

    /// The template a value from here is shown by; None for a value shown alone: the subgenre's, which every choice of a
    /// new song starts with, and the name of a clip's first pattern.
    fn template(self) -> Option<&'static str> {
        match self {
            InheritedFrom::EnergyCurve => Some(marks::MSG_FROM_ENERGY_CURVE_SHOWN),
            InheritedFrom::Energy => Some(marks::MSG_FROM_ENERGY_SHOWN),
            InheritedFrom::Type => Some(marks::MSG_FROM_TYPE_SHOWN),
            InheritedFrom::Pattern => Some(marks::MSG_FROM_PATTERN_SHOWN),
            InheritedFrom::Scene => Some(marks::MSG_FROM_SCENE_SHOWN),
            InheritedFrom::Song => Some(marks::MSG_FROM_SONG_VALUE_SHOWN),
            InheritedFrom::Set => Some(marks::MSG_FROM_SET_SHOWN),
            InheritedFrom::Named(_) => Some(marks::MSG_FROM_NAMED_SHOWN),
            InheritedFrom::Subgenre | InheritedFrom::FirstPattern => None,
        }
    }
}

/// The name of what gives an object a value where it is, such as another row of the page by its label, and the value;
/// None where nothing gives one.
pub(crate) type NamedValue<O, C> = fn(&O, &C) -> Option<(&'static str, PlainValue)>;

/// A setting's value from above: from one place, or from something that is shown by its name, which depends on where the
/// object is.
pub(crate) enum InheritedValue<O, C> {
    Of(InheritedFrom, fn(&O, &C) -> PlainValue),
    OfNamed(NamedValue<O, C>),
}

impl<O, C> InheritedValue<O, C> {
    /// Where the setting takes its value from, and the value, for an object where it stands; None where nothing there
    /// gives one, such as a player's type that sets none of a Musician's touch.
    pub(crate) fn value_for(&self, object: &O, context: &C) -> Option<(InheritedFrom, PlainValue)> {
        let given = match self {
            InheritedValue::Of(source, value) => (*source, value(object, context)),
            InheritedValue::OfNamed(value) => {
                let (label, value) = value(object, context)?;
                (InheritedFrom::Named(label), value)
            }
        };
        (given.1 != PlainValue::Nothing).then_some(given)
    }
}
