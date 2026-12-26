// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A time setting, such as an Arp's Step or an Accompaniment's Bar: a count of bars, saved as its whole number, or a
//! length in whole notes, saved as its fraction.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;

use crate::schema::validation::time_length;

/// A time setting: a count of bars, or a length in whole notes under a whole one, such as 1/16.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarsOrLength {
    Bars(i64),
    Length(Rational),
}

impl BarsOrLength {
    /// The time in whole notes, a count of bars at a bar's length.
    pub fn to_whole_notes(self, bar: Rational) -> Rational {
        match self {
            BarsOrLength::Bars(count) => bar * Rational::whole(i128::from(count)),
            BarsOrLength::Length(length) => length,
        }
    }
}

/// One bar, the time a kind's value starts at where its setting names no default of its own.
impl Default for BarsOrLength {
    fn default() -> BarsOrLength {
        BarsOrLength::Bars(1)
    }
}

impl AsPlain for BarsOrLength {
    /// A count of bars as its whole number, a length as its fraction, as the file saves each.
    fn to_plain(&self) -> PlainValue {
        match self {
            BarsOrLength::Bars(count) => PlainValue::Whole(*count),
            BarsOrLength::Length(length) => PlainValue::Text(length.to_string()),
        }
    }

    fn from_plain(plain: &PlainValue) -> Option<BarsOrLength> {
        let data = match plain {
            PlainValue::Whole(count) => Data::whole(*count),
            PlainValue::Text(text) => Data::text(text),
            PlainValue::Exact(length) => Data::text(&length.to_string()),
            _ => return None,
        };
        time_length(&data).ok()
    }

    /// The time a typed text is, such as 3/8 or 2; refused where it is no time.
    fn typed(text: &str) -> Result<BarsOrLength, ValueError> {
        time_length(&Data::text(text.trim())).map_err(|refusal| refusal.error)
    }
}
