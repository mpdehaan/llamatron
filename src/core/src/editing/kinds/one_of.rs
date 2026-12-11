// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One word of a list, such as a division of the beat or a scene's kind of section, the list's own code turning the
//! word into what it carries.

use crate::data::Data;
use crate::editing::allowed::{Choice, Offered};
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;

/// The words offered, in their order: each shown by the name beside it, or each shown as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Words {
    Named(&'static [(&'static str, &'static str)]),
    AsWritten(&'static [&'static str]),
}

/// One of a list's words, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OneOf {
    words: Words,
}

impl OneOf {
    /// One of a table's words, each shown by the name beside it.
    pub const fn named(table: &'static [(&'static str, &'static str)]) -> OneOf {
        OneOf { words: Words::Named(table) }
    }

    /// One of a list's words, each shown as written.
    pub const fn as_written(words: &'static [&'static str]) -> OneOf {
        OneOf { words: Words::AsWritten(words) }
    }

    /// Each word with the name it is shown by.
    fn shown(&self) -> Vec<(&'static str, &'static str)> {
        match self.words {
            Words::Named(table) => table.to_vec(),
            Words::AsWritten(words) => words.iter().map(|word| (*word, *word)).collect(),
        }
    }

    fn words(&self) -> Vec<&'static str> {
        self.shown().into_iter().map(|(word, _)| word).collect()
    }

    /// The list's own copy of one of its words.
    fn offered_word(&self, word: &str) -> Option<&'static str> {
        self.words().into_iter().find(|each| *each == word)
    }
}

impl Kind for OneOf {
    type Value = &'static str;
    type Start = &'static str;

    fn started(&self, start: &'static str) -> &'static str {
        start
    }

    fn unset(&self) -> &'static str {
        self.words().first().copied().unwrap_or_default()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<&'static str, Refused> {
        let found = data.as_str().and_then(|word| self.offered_word(word));
        found.ok_or_else(|| not_a_choice(wording, &self.words(), data))
    }

    fn written(&self, value: &&'static str) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &&'static str) -> Plain {
        Plain::Text(value.to_string())
    }

    fn value_of(&self, plain: &Plain) -> Option<&'static str> {
        match plain {
            Plain::Text(word) => self.offered_word(word),
            _ => None,
        }
    }

    fn offered(&self) -> Offered {
        let choices = self.shown().into_iter().map(|(word, name)| Choice {
            value: Plain::Text(word.to_string()),
            shown: name.to_string(),
        });
        Offered::Listed(choices.collect())
    }

    fn control(&self) -> Control {
        Control::Chosen
    }
}
