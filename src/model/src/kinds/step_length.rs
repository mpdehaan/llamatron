// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length in whole notes, such as a pattern's step size: a whole number or a fraction, more than nothing and at most
//! a longest, written as text as a page types or picks it.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_core::editing::setting_declaration::Wording;
use llamatron_math::rational::Rational;

use super::refused_by;
use crate::schema::validation::length_up_to;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepLengthKind {
    longest: i64,
}

impl StepLengthKind {
    /// Lengths up to a longest, in whole notes.
    pub const fn at_most(longest: i64) -> StepLengthKind {
        StepLengthKind { longest }
    }
}

impl ValueKind for StepLengthKind {
    type Value = Rational;
    /// A length as a file writes it, such as a sixteenth.
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> Rational {
        Rational::parse(default).unwrap_or_else(|_| self.kind_default())
    }

    fn kind_default(&self) -> Rational {
        Rational::ZERO
    }

    /// A length written as a whole number or a fraction, up to the longest; one too long has the longest nearest it,
    /// anything else that is no length none.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Rational, RefusalWithNearest> {
        length_up_to(data, Rational::whole(self.longest.into())).map_err(refused_by)
    }

    fn written(&self, value: &Rational) -> Data {
        Data::text(&value.to_string())
    }

    /// The length as a page types or picks it.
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
        ControlKind::Typed
    }
}
