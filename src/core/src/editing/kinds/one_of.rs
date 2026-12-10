// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One word of a table whose entries carry more than a word, such as a division of the beat with its length, the
//! table's own code turning the word into what it carries.

use crate::data::Data;
use crate::editing::allowed::{Allowed, Choice};
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refusal;

/// One of a table's words, each shown by the name at its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OneOf {
    words: &'static [&'static str],
    names: &'static [&'static str],
}

impl OneOf {
    pub const fn named(words: &'static [&'static str], names: &'static [&'static str]) -> OneOf {
        OneOf { words, names }
    }

    /// The table's own copy of one of its words.
    fn offered(&self, word: &str) -> Option<&'static str> {
        self.words.iter().find(|each| **each == word).copied()
    }
}

impl Kind for OneOf {
    type Value = &'static str;
    type Start = &'static str;

    fn started(&self, start: &'static str) -> &'static str {
        start
    }

    fn unset(&self) -> &'static str {
        self.words.first().copied().unwrap_or_default()
    }

    fn read(&self, data: &Data) -> Option<&'static str> {
        self.offered(data.as_str()?)
    }

    fn written(&self, value: &&'static str) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &&'static str) -> Plain {
        Plain::Text(value.to_string())
    }

    fn value_of(&self, plain: &Plain) -> Option<&'static str> {
        match plain {
            Plain::Text(word) => self.offered(word),
            _ => None,
        }
    }

    fn checked(&self, name: &str, value: &&'static str) -> Result<(), Refusal> {
        match self.offered(value) {
            Some(_) => Ok(()),
            None => Err(not_a_choice(name, self.words, (*value).into())),
        }
    }

    fn allowed<O>(&self) -> Allowed<O, ()> {
        let named = self.words.iter().zip(self.names.iter());
        let offered = named.map(|(word, name)| Choice {
            value: Plain::Text(word.to_string()),
            shown: name.to_string(),
        });
        Allowed::Listed(offered.collect())
    }

    fn control(&self) -> Control {
        Control::Chosen
    }
}
