// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's value as a front end shows and edits it, whatever the setting's own type: a whole number, an exact
//! number, yes or no, a text, a list of names, or nothing set. Each typed value an object's getter gives or its setter takes says how it becomes one.

use llamatron_math::rational::Rational;

use crate::data::Data;

/// A setting's value as a front end shows and edits it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plain {
    Whole(i64),
    Exact(Rational),
    Flag(bool),
    Text(String),
    Names(Vec<String>),
    Nothing,
}

impl Plain {
    /// The plain value some of a set's data holds; nothing for no data, or data that is no one value.
    pub fn of(value: Option<&Data>) -> Plain {
        match value {
            None | Some(Data::Null) => Plain::Nothing,
            Some(Data::Whole(whole)) => i64::try_from(*whole).map_or(Plain::Nothing, Plain::Whole),
            Some(Data::Float(float)) => Plain::Exact(Rational::from_float(*float)),
            Some(Data::Bool(flag)) => Plain::Flag(*flag),
            Some(Data::Text(text)) => Plain::Text(text.clone()),
            Some(Data::List(items)) => Plain::Names(items.iter().map(Data::as_written).collect()),
            Some(Data::Map(_)) => Plain::Nothing,
        }
    }

    /// The value as a set's data holds it; None for nothing.
    pub fn into_data(self) -> Option<Data> {
        match self {
            Plain::Nothing => None,
            Plain::Whole(whole) => Some(Data::whole(whole)),
            Plain::Exact(exact) if exact.is_whole() => Some(Data::Whole(exact.numerator())),
            Plain::Exact(exact) => Some(Data::Float(exact.to_float())),
            Plain::Flag(flag) => Some(Data::Bool(flag)),
            Plain::Text(text) => Some(Data::text(&text)),
            Plain::Names(names) => {
                Some(Data::List(names.iter().map(|name| Data::text(name)).collect()))
            }
        }
    }
}

/// A typed value an object's getter gives and its setter takes, and how it becomes a plain value and back.
pub trait AsPlain: Sized {
    fn to_plain(&self) -> Plain;

    /// The typed value a plain value stands for; None where the plain value is of another kind.
    fn from_plain(plain: &Plain) -> Option<Self>;
}

impl AsPlain for i64 {
    fn to_plain(&self) -> Plain {
        Plain::Whole(*self)
    }

    fn from_plain(plain: &Plain) -> Option<i64> {
        match plain {
            Plain::Whole(whole) => Some(*whole),
            _ => None,
        }
    }
}

impl AsPlain for bool {
    fn to_plain(&self) -> Plain {
        Plain::Flag(*self)
    }

    fn from_plain(plain: &Plain) -> Option<bool> {
        match plain {
            Plain::Flag(flag) => Some(*flag),
            _ => None,
        }
    }
}

impl AsPlain for String {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.clone())
    }

    fn from_plain(plain: &Plain) -> Option<String> {
        match plain {
            Plain::Text(text) => Some(text.clone()),
            _ => None,
        }
    }
}

impl AsPlain for Rational {
    fn to_plain(&self) -> Plain {
        Plain::Exact(*self)
    }

    fn from_plain(plain: &Plain) -> Option<Rational> {
        match plain {
            Plain::Exact(exact) => Some(*exact),
            Plain::Whole(whole) => Some(Rational::whole(i128::from(*whole))),
            _ => None,
        }
    }
}

impl AsPlain for Vec<String> {
    fn to_plain(&self) -> Plain {
        Plain::Names(self.clone())
    }

    fn from_plain(plain: &Plain) -> Option<Vec<String>> {
        match plain {
            Plain::Names(names) => Some(names.clone()),
            _ => None,
        }
    }
}

/// A value a setting may leave unset: nothing where it is unset.
impl<T: AsPlain> AsPlain for Option<T> {
    fn to_plain(&self) -> Plain {
        self.as_ref().map_or(Plain::Nothing, T::to_plain)
    }

    fn from_plain(plain: &Plain) -> Option<Option<T>> {
        match plain {
            Plain::Nothing => Some(None),
            _ => T::from_plain(plain).map(Some),
        }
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
        assert_eq!(unset.to_plain(), Plain::Nothing);
        assert_eq!(Option::<i64>::from_plain(&Plain::Nothing), Some(None));
        assert_eq!(i64::from_plain(&Plain::Flag(true)), None);
    }
}
