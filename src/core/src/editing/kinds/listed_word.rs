// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One word of a list, such as a division of the beat or a scene's kind of section, the list's own code turning the
//! word into what it carries.

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

/// The words offered, in their order: each shown by the name beside it, in a table written out or one its owner builds
/// once, or each shown as written.
#[derive(Clone, Copy, Debug)]
enum WordNaming {
    Named(&'static [(&'static str, &'static str)]),
    Built(fn() -> &'static [(&'static str, &'static str)]),
    AsWritten(&'static [&'static str]),
}

/// One of a list's words, in its order.
#[derive(Clone, Copy, Debug)]
pub struct ListedWordKind {
    words: WordNaming,
}

impl ListedWordKind {
    /// One of a table's words, each shown by the name beside it.
    pub const fn named(table: &'static [(&'static str, &'static str)]) -> ListedWordKind {
        ListedWordKind { words: WordNaming::Named(table) }
    }

    /// One of the words of a table its owner builds once, such as from a registry, each shown by the name beside it.
    pub const fn built(table: fn() -> &'static [(&'static str, &'static str)]) -> ListedWordKind {
        ListedWordKind { words: WordNaming::Built(table) }
    }

    /// One of a list's words, each shown as written.
    pub const fn as_written(words: &'static [&'static str]) -> ListedWordKind {
        ListedWordKind { words: WordNaming::AsWritten(words) }
    }

    /// Each word with the name it is shown by.
    fn shown(&self) -> Vec<(&'static str, &'static str)> {
        match self.words {
            WordNaming::Named(table) => table.to_vec(),
            WordNaming::Built(table) => table().to_vec(),
            WordNaming::AsWritten(words) => words.iter().map(|word| (*word, *word)).collect(),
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

impl ValueKind for ListedWordKind {
    type Value = &'static str;
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> &'static str {
        default
    }

    fn kind_default(&self) -> &'static str {
        self.words().first().copied().unwrap_or_default()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<&'static str, NearestValueError> {
        let found = data.as_str().and_then(|word| self.offered_word(word));
        found.ok_or_else(|| not_a_choice(wording, &self.words(), data))
    }

    fn written(&self, value: &&'static str) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &&'static str) -> PlainValue {
        PlainValue::Text(value.to_string())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<&'static str> {
        match plain {
            PlainValue::Text(word) => self.offered_word(word),
            _ => None,
        }
    }

    fn offered(&self) -> KindValues {
        let choices = self
            .shown()
            .into_iter()
            .map(|(word, name)| LabeledChoice::word(word, name.to_string()));
        KindValues::Listed(choices.collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}
