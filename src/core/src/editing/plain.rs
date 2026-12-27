// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's value as a front end shows and edits it, whatever the setting's own type: a whole number, an exact
//! number, yes or no, a text, a list of plain values, or nothing set. Each typed value an object's getter gives or its setter takes says how it becomes one.

use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::data::Data;
use crate::editing::value_error::ValueError;

/// A setting's value as a front end shows and edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PlainValue {
    Whole(i64),
    Exact(Rational),
    Flag(bool),
    Text(String),
    List(Vec<PlainValue>),
    #[default]
    Nothing,
}

/// The finest a number typed, or a length played, is taken to: the nearest fraction of at most a million parts.
pub const FINEST_NUMBER: i128 = 1_000_000;

/// The keys a choice of no and of yes are told apart by among a picker's choices, which no word or number takes.
const FLAG_KEYS: [&str; 2] = ["\u{0}no", "\u{0}yes"];

/// What joins the keys of a list's items into the key of a choice of the list, such as a time's amount and unit, which
/// no word or number has.
const LIST_KEY_JOIN: &str = "\u{1f}";

impl PlainValue {
    /// The plain value some of a set's data holds; nothing for no data, or data that is no one value.
    pub fn of(value: Option<&Data>) -> PlainValue {
        match value {
            None | Some(Data::Null) => PlainValue::Nothing,
            Some(Data::Whole(whole)) => {
                i64::try_from(*whole).map_or(PlainValue::Nothing, PlainValue::Whole)
            }
            Some(Data::Float(float)) => PlainValue::Exact(Rational::from_float(*float)),
            Some(Data::Fraction(fraction)) => PlainValue::Exact(*fraction),
            Some(Data::Bool(flag)) => PlainValue::Flag(*flag),
            Some(Data::Text(text)) => PlainValue::Text(text.clone()),
            Some(Data::List(items)) => {
                PlainValue::List(items.iter().map(|item| PlainValue::of(Some(item))).collect())
            }
            Some(Data::Map(_)) => PlainValue::Nothing,
            Some(Data::Bytes(bytes)) => PlainValue::Text(Data::bytes_text(bytes)),
        }
    }

    /// The value as a set's data holds it; None for nothing.
    pub fn into_data(self) -> Option<Data> {
        match self {
            PlainValue::Nothing => None,
            PlainValue::Whole(whole) => Some(Data::whole(whole)),
            PlainValue::Exact(exact) => Some(Data::fraction(exact)),
            PlainValue::Flag(flag) => Some(Data::Bool(flag)),
            PlainValue::Text(text) => Some(Data::text(&text)),
            PlainValue::List(items) => Some(Data::List(
                items.into_iter().map(|item| item.into_data().unwrap_or(Data::Null)).collect(),
            )),
        }
    }

    /// The key a choice of the value is told apart by among its picker's choices, never shown: its word or digits, an
    /// exact number's fraction, or a key of its own for yes and for no; None for any other value.
    pub fn choice_key(&self) -> Option<String> {
        match self {
            PlainValue::Flag(flag) => Some(FLAG_KEYS[usize::from(*flag)].to_string()),
            PlainValue::Exact(exact) => Some(exact.to_string()),
            PlainValue::List(items) => {
                let keys: Option<Vec<String>> = items.iter().map(PlainValue::choice_key).collect();
                Some(keys?.join(LIST_KEY_JOIN))
            }
            _ => self.choice_text(),
        }
    }

    /// The value as a choice is written: a word as it is, a number in its digits; None for any other value.
    pub fn choice_text(&self) -> Option<String> {
        match self {
            PlainValue::Text(text) => Some(text.clone()),
            PlainValue::Whole(whole) => Some(whole.to_string()),
            _ => None,
        }
    }

    /// The value, a number past the lowest or highest taking the nearest of them.
    pub(crate) fn clamped(self, (lowest, highest): (i64, i64)) -> PlainValue {
        let exact = |whole: i64| Rational::whole(whole.into());
        match self {
            PlainValue::Whole(whole) => PlainValue::Whole(whole.clamp(lowest, highest)),
            PlainValue::Exact(value) => {
                PlainValue::Exact(value.clamp(exact(lowest), exact(highest)))
            }
            other => other,
        }
    }
}

/// A typed value an object's getter gives and its setter takes, and how it becomes a plain value and back.
pub trait AsPlain: Sized {
    fn to_plain(&self) -> PlainValue;

    /// The typed value a plain value stands for; None where the plain value is of another kind.
    fn from_plain(plain: &PlainValue) -> Option<Self>;

    /// The value a person's typed text stands for; refused where the text is none, or the value is never typed.
    fn typed(_text: &str) -> Result<Self, ValueError> {
        Err(ValueError::wrong_kind())
    }
}

impl AsPlain for i64 {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Whole(*self)
    }

    fn from_plain(plain: &PlainValue) -> Option<i64> {
        match plain {
            PlainValue::Whole(whole) => Some(*whole),
            _ => None,
        }
    }

    fn typed(text: &str) -> Result<i64, ValueError> {
        Rational::parse_whole(text).map_err(|_| {
            ValueError::new(named(errors::ERR_TYPED_NOT_AN_INTEGER, &[(fill::TEXT, text.into())]))
        })
    }
}

impl AsPlain for bool {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Flag(*self)
    }

    fn from_plain(plain: &PlainValue) -> Option<bool> {
        match plain {
            PlainValue::Flag(flag) => Some(*flag),
            _ => None,
        }
    }
}

impl AsPlain for String {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Text(self.clone())
    }

    fn from_plain(plain: &PlainValue) -> Option<String> {
        match plain {
            PlainValue::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn typed(text: &str) -> Result<String, ValueError> {
        Ok(text.to_string())
    }
}

impl AsPlain for Rational {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Exact(*self)
    }

    fn from_plain(plain: &PlainValue) -> Option<Rational> {
        match plain {
            PlainValue::Exact(exact) => Some(*exact),
            PlainValue::Whole(whole) => Some(Rational::whole(i128::from(*whole))),
            _ => None,
        }
    }

    /// A whole number, a fraction such as 1/8, or a decimal; one finer than a millionth as the nearest that is not, so
    /// that a song's exact times keep room for it.
    fn typed(text: &str) -> Result<Rational, ValueError> {
        let text = text.trim();
        let number = Rational::parse(text).map_err(|_| {
            ValueError::new(named(errors::ERR_NOT_A_LENGTH, &[(fill::TEXT, text.into())]))
        })?;
        Ok(number.limit_denominator(FINEST_NUMBER))
    }
}

impl AsPlain for Vec<String> {
    fn to_plain(&self) -> PlainValue {
        PlainValue::List(self.iter().map(String::to_plain).collect())
    }

    fn from_plain(plain: &PlainValue) -> Option<Vec<String>> {
        match plain {
            PlainValue::List(items) => items.iter().map(String::from_plain).collect(),
            _ => None,
        }
    }
}

/// A value a setting may leave unset: nothing where it is unset.
impl<T: AsPlain> AsPlain for Option<T> {
    fn to_plain(&self) -> PlainValue {
        self.as_ref().map_or(PlainValue::Nothing, T::to_plain)
    }

    fn from_plain(plain: &PlainValue) -> Option<Option<T>> {
        match plain {
            PlainValue::Nothing => Some(None),
            _ => T::from_plain(plain).map(Some),
        }
    }

    fn typed(text: &str) -> Result<Option<T>, ValueError> {
        T::typed(text).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_value_comes_back_from_its_plain_value() {
        let count: i64 = 4;
        assert_eq!(i64::from_plain(&count.to_plain()), Some(count));
        assert_eq!(bool::from_plain(&true.to_plain()), Some(true));
        let name = String::from("verse 1");
        assert_eq!(String::from_plain(&name.to_plain()), Some(name));
    }

    #[test]
    fn an_unset_value_is_nothing_and_a_plain_value_of_another_kind_is_refused() {
        let unset: Option<i64> = None;
        assert_eq!(unset.to_plain(), PlainValue::Nothing);
        assert_eq!(Option::<i64>::from_plain(&PlainValue::Nothing), Some(None));
        assert_eq!(i64::from_plain(&PlainValue::Flag(true)), None);
    }
}
