// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a list of lengths or ratios, such as a division of the beat or a ratio to the note: stored as the rational it
//! is, saved as its number (a whole number, else its fraction, such as 3/16), and shown by the text its formatter makes.

use llamatron_math::Rational;

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::listed_number::ListedNumberKind;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

/// The list's lengths or ratios, in their order, as a function gives them, each shown by its formatter's text.
#[derive(Clone, Copy, Debug)]
pub struct ListedRationalKind {
    values: fn() -> &'static [Rational],
    shown: fn(Rational) -> String,
}

impl ListedRationalKind {
    /// One of the values a function gives, such as a table its owner builds once, each shown by the text a formatter
    /// makes of it.
    pub const fn shown_by(
        values: fn() -> &'static [Rational],
        shown: fn(Rational) -> String,
    ) -> Self {
        ListedRationalKind { values, shown }
    }

    /// The same list as a listed number, which checks and offers its values.
    fn listed(&self) -> ListedNumberKind<Rational> {
        ListedNumberKind::shown_by((self.values)(), self.shown)
    }
}

impl ValueKind for ListedRationalKind {
    type Value = Rational;
    type Default = Rational;

    fn default_value(&self, default: Rational) -> Rational {
        default
    }

    fn kind_default(&self) -> Rational {
        self.listed().kind_default()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<Rational, NearestValueError> {
        self.listed().taken(wording, data)
    }

    fn written(&self, value: &Rational) -> Data {
        Data::fraction(*value)
    }

    /// The value as its saved number reads back: a whole number where it is whole, else the exact number.
    fn to_plain(&self, value: &Rational) -> PlainValue {
        PlainValue::of(Some(&Data::fraction(*value)))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Rational> {
        self.listed().value_of(plain)
    }

    fn offered(&self) -> KindValues {
        let shown = self.shown;
        let choices = (self.values)()
            .iter()
            .map(|value| LabeledChoice::of(self.to_plain(value), shown(*value)));
        KindValues::Listed(choices.collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALVES: [Rational; 2] =
        [Rational::from_lowest_terms(1, 2), Rational::from_lowest_terms(3, 2)];
    const UNLISTED: (i128, i128) = (2, 3);
    const NAME: &str = "Halves";

    fn halves() -> &'static [Rational] {
        &HALVES
    }

    /// Each listed value is saved as its fraction and read back from it; a value the list does not offer is refused.
    #[test]
    fn a_listed_rational_is_saved_as_its_fraction_and_read_back() {
        let kind = ListedRationalKind::shown_by(halves, |half| half.to_string());
        let wording = Wording { name: NAME, text: None };
        for half in HALVES {
            let saved = kind.written(&half);
            assert_eq!(saved, Data::Fraction(half));
            assert_eq!(kind.taken(&wording, &saved).ok(), Some(half));
        }
        assert_eq!(kind.kind_default(), HALVES[0]);
        let unlisted = Data::fraction(Rational::new(UNLISTED.0, UNLISTED.1));
        assert!(kind.taken(&wording, &unlisted).is_err());
    }
}
