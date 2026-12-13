// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a list of lengths or ratios, such as a division of the beat or a ratio to the note: held as the rational it
//! is, written and offered by its word in the list.

use llamatron_math::Rational;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::listed_word::ListedWordKind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

/// The list's words, and what each word is as a rational, in the list's notation.
#[derive(Clone, Copy, Debug)]
pub struct ListedRationalKind {
    words: ListedWordKind,
    value: fn(&str) -> Option<Rational>,
}

impl ListedRationalKind {
    /// One of a list's words, read as a rational by its notation.
    pub const fn read_by(words: ListedWordKind, value: fn(&str) -> Option<Rational>) -> Self {
        ListedRationalKind { words, value }
    }

    /// The word the list writes a value by, if it offers it.
    fn word(&self, value: Rational) -> Option<&'static str> {
        let KindValues::Listed(offered) = self.words.offered() else {
            return None;
        };
        offered
            .into_iter()
            .filter_map(|choice| self.words.value_of(&choice.value))
            .find(|word| (self.value)(word) == Some(value))
    }

    /// The value one of the list's words is.
    fn read(&self, word: &str) -> Option<Rational> {
        (self.value)(word)
    }
}

impl ValueKind for ListedRationalKind {
    type Value = Rational;
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> Rational {
        self.read(default).unwrap_or_else(|| self.kind_default())
    }

    fn kind_default(&self) -> Rational {
        self.read(self.words.kind_default()).unwrap_or(Rational::ZERO)
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<Rational, NearestValueError> {
        let word = self.words.taken(wording, data)?;
        self.read(word).ok_or_else(|| not_a_choice(wording, &[word], data))
    }

    fn written(&self, value: &Rational) -> Data {
        self.word(*value).map_or(Data::Null, Data::text)
    }

    fn to_plain(&self, value: &Rational) -> PlainValue {
        self.words.to_plain(&self.word(*value).unwrap_or_default())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Rational> {
        self.words.value_of(plain).and_then(|word| self.read(word))
    }

    fn offered(&self) -> KindValues {
        self.words.offered()
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALVES: &[&str] = &["1/2", "3/2"];
    const UNLISTED: &str = "2/3";

    fn halves() -> ListedRationalKind {
        ListedRationalKind::read_by(ListedWordKind::as_written(HALVES), |word| {
            Rational::parse(word).ok()
        })
    }

    #[test]
    fn a_listed_rational_is_held_as_its_value_and_written_by_its_word() {
        let kind = halves();
        let wording = Wording { name: HALVES[0], text: None };
        let read = |word: &str| Rational::parse(word).expect("a listed word reads");
        let taken = kind.taken(&wording, &Data::text(HALVES[1])).expect("a listed word");
        assert_eq!(taken, read(HALVES[1]));
        assert_eq!(kind.written(&taken), Data::text(HALVES[1]));
        assert_eq!(kind.kind_default(), read(HALVES[0]));
        assert!(kind.taken(&wording, &Data::text(UNLISTED)).is_err());
    }
}
