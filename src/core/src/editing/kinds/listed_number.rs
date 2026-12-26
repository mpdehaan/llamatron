// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a list of numbers, each shown by a text its kind's formatter makes, such as a sample rate or a tape's speed:
//! saved as its number.

use std::fmt::{Debug, Display};

use llamatron_math::Rational;

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

/// A number a list may offer: a whole number, or an exact one such as 7.5, each saved as the number it is.
pub trait ListedValue: Copy + PartialEq + Debug + Display + Default + AsPlain + 'static {
    /// The number as the file saves it.
    fn to_data(self) -> Data;

    /// The number a file's value is; None for a value that is no number of the kind.
    fn from_data(data: &Data) -> Option<Self>;
}

impl ListedValue for i64 {
    fn to_data(self) -> Data {
        Data::whole(self)
    }

    fn from_data(data: &Data) -> Option<i64> {
        data.as_i64()
    }
}

impl ListedValue for Rational {
    fn to_data(self) -> Data {
        Data::exact(self)
    }

    fn from_data(data: &Data) -> Option<Rational> {
        match data {
            Data::Whole(whole) => Some(Rational::whole(*whole)),
            Data::Float(float) => Some(Rational::from_float(*float)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ListedNumberKind<N: ListedValue = i64> {
    values: &'static [N],
    shown: fn(N) -> String,
}

impl<N: ListedValue> ListedNumberKind<N> {
    pub const fn shown_by(values: &'static [N], shown: fn(N) -> String) -> ListedNumberKind<N> {
        ListedNumberKind { values, shown }
    }
}

impl<N: ListedValue> ValueKind for ListedNumberKind<N> {
    type Value = N;
    type Default = N;

    fn default_value(&self, default: N) -> N {
        default
    }

    fn kind_default(&self) -> N {
        self.values.first().copied().unwrap_or_default()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<N, NearestValueError> {
        let found = N::from_data(data).filter(|value| self.values.contains(value));
        let written = || self.values.iter().map(N::to_string).collect::<Vec<_>>();
        found.ok_or_else(|| not_a_choice(wording, &written(), data))
    }

    fn written(&self, value: &N) -> Data {
        value.to_data()
    }

    /// The number as its saved data reads, so that an exact number that is whole is the whole number a file gives back.
    fn to_plain(&self, value: &N) -> PlainValue {
        PlainValue::of(Some(&value.to_data()))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<N> {
        N::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        let offered = self
            .values
            .iter()
            .map(|number| LabeledChoice::of(self.to_plain(number), (self.shown)(*number)));
        KindValues::Listed(offered.collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [i64; 2] = [0, 8000];
    const OFF_SHOWN: &str = "Off";
    /// Speeds of which one is no whole number, and a speed none of them is.
    const SPEEDS: [Rational; 2] = [Rational::from_lowest_terms(15, 2), Rational::whole(15)];
    const HALF_A_SPEED: (i128, i128) = (15, 4);

    /// A rate shown by its digits, but none shown by a word.
    fn rate_shown(rate: i64) -> String {
        if rate == 0 {
            OFF_SHOWN.to_string()
        } else {
            rate.to_string()
        }
    }

    #[test]
    fn a_listed_number_offers_each_value_shown_by_its_text_and_refuses_any_other() {
        let listed = ListedNumberKind::shown_by(&RATES, rate_shown);
        let KindValues::Listed(offered) = listed.offered() else {
            panic!("a listed number offers a list");
        };
        let shown: Vec<String> = offered.into_iter().map(|choice| choice.label).collect();
        assert_eq!(shown, [OFF_SHOWN.to_string(), RATES[1].to_string()]);
        let wording = Wording { name: OFF_SHOWN, text: None };
        assert!(listed.taken(&wording, &Data::whole(RATES[1])).is_ok());
        assert!(listed.taken(&wording, &Data::whole(RATES[1] + 1)).is_err());
        assert_eq!(listed.kind_default(), RATES[0]);
    }

    /// An exact number is saved as its number, a decimal where it is no whole number, and read back from it, its choice
    /// the plain value its saved number reads as; a number the list does not offer is refused.
    #[test]
    fn a_listed_exact_number_is_saved_as_its_number_and_read_back() {
        let listed = ListedNumberKind::shown_by(&SPEEDS, |speed| speed.to_string());
        let wording = Wording { name: OFF_SHOWN, text: None };
        for speed in SPEEDS {
            let saved = listed.written(&speed);
            assert_eq!(saved, Data::exact(speed));
            assert_eq!(listed.taken(&wording, &saved).ok(), Some(speed));
            assert_eq!(
                listed.to_plain(&speed),
                PlainValue::of(Some(&saved)),
                "its choice is its saved number"
            );
        }
        let half = Rational::new(HALF_A_SPEED.0, HALF_A_SPEED.1);
        assert!(listed.taken(&wording, &Data::exact(half)).is_err());
    }
}
