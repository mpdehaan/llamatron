// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length in the unit its setting declares, such as an Over's bars: more than nothing, written in a file as a plain
//! number or fraction (`2` two bars, `1/4` a quarter bar), never in words.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::setting::Wording;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::rational::Rational;

use crate::schema::validation::{fraction_data, positive_length};

/// The unit a length setting is measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    /// Bars of the song the length plays in.
    Bars,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LengthKind {
    unit: LengthUnit,
}

impl LengthKind {
    pub(crate) const fn new(unit: LengthUnit) -> LengthKind {
        LengthKind { unit }
    }

    /// A length of this kind in whole notes, at a bar's length in whole notes.
    pub fn to_whole_notes(&self, length: Rational, bar: Rational) -> Rational {
        match self.unit {
            LengthUnit::Bars => length * bar,
        }
    }
}

impl ValueKind for LengthKind {
    type Value = Rational;
    /// A length as a file writes it.
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> Rational {
        Rational::parse(default).unwrap_or_else(|_| self.kind_default())
    }

    fn kind_default(&self) -> Rational {
        Rational::ZERO
    }

    /// A whole number or a fraction more than nothing; anything else refused in the length's own words.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Rational, NearestValueError> {
        positive_length(data)
    }

    fn written(&self, value: &Rational) -> Data {
        fraction_data(*value)
    }

    /// The length as a page types or picks it, its digits the key of its choice.
    fn to_plain(&self, value: &Rational) -> PlainValue {
        PlainValue::Text(value.to_string())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Rational> {
        match plain {
            PlainValue::Text(text) => Rational::parse(text).ok(),
            other => Rational::from_plain(other),
        }
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }

    /// A length typed as a whole number or a fraction; one that is not more than nothing is refused when it is stored.
    fn typed(&self, text: &str) -> Result<Rational, ValueError> {
        Rational::typed(text)
    }
}
