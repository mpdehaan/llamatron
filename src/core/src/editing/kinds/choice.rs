// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One value of a closed set, each shown by its name.

use std::marker::PhantomData;

use crate::data::Data;
use crate::editing::allowed::{Choice as Offering, Offered};
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;
use crate::editing::word::Word;

/// One value of a closed set, each shown by the name its table gives its word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice<W: Word> {
    names: &'static [(&'static str, &'static str)],
    among: Among,
    set: PhantomData<W>,
}

/// Which of its set's words a choice offers and takes: every one, or only those its table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Among {
    EveryWord,
    NamedWords,
}

impl<W: Word> Choice<W> {
    /// A choice of every word of its set, each shown by its table's name.
    pub const fn named(names: &'static [(&'static str, &'static str)]) -> Choice<W> {
        Choice { names, among: Among::EveryWord, set: PhantomData }
    }

    /// A choice of only the words its table names, in its table's order, such as what lights a gate where it stands.
    pub const fn only_named(names: &'static [(&'static str, &'static str)]) -> Choice<W> {
        Choice { names, among: Among::NamedWords, set: PhantomData }
    }

    /// The words it offers and takes, in order.
    fn words(&self) -> Vec<&'static str> {
        match self.among {
            Among::EveryWord => W::WORDS.to_vec(),
            Among::NamedWords => self.names.iter().map(|(word, _)| *word).collect(),
        }
    }

    /// The name a person sees for a word; the word itself where the table names it not.
    fn shown(&self, word: &'static str) -> &'static str {
        self.names.iter().find(|(named, _)| *named == word).map_or(word, |(_, name)| name)
    }
}

impl<W: Word> Kind for Choice<W> {
    type Value = W;
    type Start = W;

    fn started(&self, start: W) -> W {
        start
    }

    fn unset(&self) -> W {
        W::ALL[0]
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<W, Refused> {
        let words = self.words();
        let found = data.as_str().filter(|word| words.contains(word)).and_then(W::from_word);
        found.ok_or_else(|| not_a_choice(wording, &words, data))
    }

    fn written(&self, value: &W) -> Data {
        Data::text(value.word())
    }

    fn to_plain(&self, value: &W) -> Plain {
        Plain::Text(value.word().to_string())
    }

    fn value_of(&self, plain: &Plain) -> Option<W> {
        match plain {
            Plain::Text(word) if self.words().contains(&word.as_str()) => W::from_word(word),
            _ => None,
        }
    }

    fn offered(&self) -> Offered {
        let offered = self.words().into_iter().map(|word| Offering {
            value: Plain::Text(word.to_string()),
            shown: self.shown(word).to_string(),
        });
        Offered::Listed(offered.collect())
    }

    fn control(&self) -> Control {
        Control::Chosen
    }
}
