// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length in whole notes, such as a pattern's step size: a whole number or a fraction, more than nothing and at most
//! a longest, written as text; a page picks it from the lengths the kind offers, each twice the one before, from a
//! sixty-fourth up to the longest, and a file may hold any other.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{KindValues, LabeledChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::setting::Wording;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::rational::Rational;

use crate::schema::validation::length_up_to;

/// The shortest length a page offers, in whole notes: the denominator of a sixty-fourth.
const SHORTEST_PART: i128 = 64;
/// How much longer each length offered is than the one before.
const LENGTHENED: i128 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepLengthKind {
    longest: i64,
}

impl StepLengthKind {
    /// Lengths up to a longest, in whole notes.
    pub(crate) const fn at_most(longest: i64) -> StepLengthKind {
        StepLengthKind { longest }
    }

    /// The lengths a page offers, shortest first: a sixty-fourth, then each twice the one before, up to the longest.
    pub fn lengths(&self) -> Vec<Rational> {
        let longest = Rational::whole(self.longest.into());
        let mut lengths = vec![Rational::new(1, SHORTEST_PART)];
        while let Some(next) = lengths.last().map(|last| *last * Rational::whole(LENGTHENED)) {
            if next > longest {
                break;
            }
            lengths.push(next);
        }
        lengths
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
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Rational, NearestValueError> {
        length_up_to(data, Rational::whole(self.longest.into()))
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
        let choice =
            |length: Rational| LabeledChoice::word(&length.to_string(), length.to_string());
        KindValues::Listed(self.lengths().into_iter().map(choice).collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}
