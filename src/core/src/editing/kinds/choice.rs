// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One value of a closed set, each shown by its name.

use std::marker::PhantomData;

use crate::data::Data;
use crate::editing::allowed::{KindValues, ShownChoice as Offering};
use crate::editing::control::ControlKind;
use crate::editing::kind::ValueKind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::PlainValue;
use crate::editing::refusal::RefusalWithNearest;
use crate::editing::setting_declaration::Wording;
use crate::editing::word::ClosedSet;

/// One value of a closed set, each shown by the name its table gives its word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceKind<W: ClosedSet> {
    names: &'static [(&'static str, &'static str)],
    among: OfferedSubset,
    set: PhantomData<W>,
}

/// Which of its set's words a choice offers and takes: every one, or only those its table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OfferedSubset {
    EveryWord,
    NamedWords,
}

impl<W: ClosedSet> ChoiceKind<W> {
    /// A choice of every word of its set, each shown by its table's name.
    pub const fn named(names: &'static [(&'static str, &'static str)]) -> ChoiceKind<W> {
        ChoiceKind { names, among: OfferedSubset::EveryWord, set: PhantomData }
    }

    /// A choice of every word of its set, each shown as written: a set whose words are the names a person sees.
    pub const fn as_written() -> ChoiceKind<W> {
        ChoiceKind::named(&[])
    }

    /// A choice of only the words its table names, in its table's order, such as what lights a gate where it stands.
    pub const fn only_named(names: &'static [(&'static str, &'static str)]) -> ChoiceKind<W> {
        ChoiceKind { names, among: OfferedSubset::NamedWords, set: PhantomData }
    }

    /// The words it offers and takes, in order.
    fn words(&self) -> Vec<&'static str> {
        match self.among {
            OfferedSubset::EveryWord => W::WORDS.to_vec(),
            OfferedSubset::NamedWords => self.names.iter().map(|(word, _)| *word).collect(),
        }
    }

    /// The name a person sees for a word; the word itself where the table names it not.
    fn shown(&self, word: &'static str) -> &'static str {
        self.names.iter().find(|(named, _)| *named == word).map_or(word, |(_, name)| name)
    }
}

impl<W: ClosedSet> ValueKind for ChoiceKind<W> {
    type Value = W;
    type Default = W;

    fn default_value(&self, default: W) -> W {
        default
    }

    fn kind_default(&self) -> W {
        W::ALL[0]
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<W, RefusalWithNearest> {
        let words = self.words();
        let found = data.as_str().filter(|word| words.contains(word)).and_then(W::from_word);
        found.ok_or_else(|| not_a_choice(wording, &words, data))
    }

    fn written(&self, value: &W) -> Data {
        Data::text(value.word())
    }

    fn to_plain(&self, value: &W) -> PlainValue {
        PlainValue::Text(value.word().to_string())
    }

    fn value_of(&self, plain: &PlainValue) -> Option<W> {
        match plain {
            PlainValue::Text(word) if self.words().contains(&word.as_str()) => W::from_word(word),
            _ => None,
        }
    }

    fn offered(&self) -> KindValues {
        let offered =
            self.words().into_iter().map(|word| Offering::word(word, self.shown(word).to_string()));
        KindValues::Listed(offered.collect())
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}
