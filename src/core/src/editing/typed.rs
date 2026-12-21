// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Numbers and lengths a person types into a box, read and checked against their bounds for every front end.

use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::editing::plain::AsPlain as _;
use crate::editing::refused::Refused;

/// The whole numbers a box takes, between two bounds, one typed outside them taking the nearer bound, as a setting's
/// field holds a value to its range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeRange {
    pub lowest: i64,
    pub highest: i64,
}

impl WholeRange {
    /// The number a text typed stands for, held to the bounds; refused only where it is no whole number.
    pub fn whole(&self, text: &str) -> Result<i64, Refused> {
        Ok(i64::typed(text)?.clamp(self.lowest, self.highest))
    }
}

/// The length a text typed stands for, above none and at most the longest; refused otherwise.
pub fn typed_length(text: &str, longest: Rational) -> Result<Rational, Refused> {
    let length = Rational::typed(text)?;
    if length <= Rational::ZERO || length > longest {
        let words = [(fill::MOST, longest.to_string().as_str().into())];
        return Err(Refused::said(named(errors::ERR_LENGTH_OUT_OF_RANGE, &words)));
    }
    Ok(length)
}

#[cfg(test)]
mod tests {
    use super::WholeRange;

    /// The bounds of the tests' box.
    const RANGE: WholeRange = WholeRange { lowest: -3, highest: 12 };

    /// A number inside the bounds is taken as typed, one past either bound takes that bound, and a word or a fraction
    /// is refused.
    #[test]
    fn a_number_typed_past_either_bound_takes_that_bound_and_a_word_is_refused() {
        let inside = 5;
        assert_eq!(RANGE.whole(&inside.to_string()), Ok(inside));
        assert_eq!(RANGE.whole(&(RANGE.highest + 1).to_string()), Ok(RANGE.highest));
        assert_eq!(RANGE.whole(&(RANGE.lowest - 1).to_string()), Ok(RANGE.lowest));
        let (word, fraction) = ("loud", "1.5");
        assert!(RANGE.whole(word).is_err());
        assert!(RANGE.whole(fraction).is_err());
    }
}
