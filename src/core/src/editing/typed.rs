// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Numbers and lengths a person types into a box, read and checked against their bounds for every front end.

use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::editing::plain::AsPlain as _;
use crate::editing::value_error::ValueError;

/// The whole numbers a box takes, between two bounds, one outside them refused in words that name them and a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeRange {
    pub lowest: i64,
    pub highest: i64,
    pub refusal: &'static str,
}

impl WholeRange {
    /// The number a text typed stands for; refused where it is no whole number or lies outside the bounds, the
    /// refusal naming a row where it names one.
    pub fn whole(&self, text: &str, row: &str) -> Result<i64, String> {
        let number = i64::typed(text).map_err(ValueError::into_message)?;
        if (self.lowest..=self.highest).contains(&number) {
            return Ok(number);
        }
        let words = [
            (fill::ROW, row.into()),
            (fill::LOW, self.lowest.into()),
            (fill::HIGH, self.highest.into()),
        ];
        Err(named(self.refusal, &words))
    }
}

/// The length a text typed stands for, above none and at most the longest; refused otherwise.
pub fn typed_length(text: &str, longest: Rational) -> Result<Rational, String> {
    let length = Rational::typed(text).map_err(ValueError::into_message)?;
    if length <= Rational::ZERO || length > longest {
        let words = [(fill::MOST, longest.to_string().as_str().into())];
        return Err(named(errors::ERR_LENGTH_OUT_OF_RANGE, &words));
    }
    Ok(length)
}
