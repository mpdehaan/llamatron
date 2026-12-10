// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One value of a closed set, each shown by its name.

use std::marker::PhantomData;

use crate::data::Data;
use crate::editing::allowed::{Choice as Offering, Offered};
use crate::editing::control::Control;
use crate::editing::key::Wording;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_a_choice;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refused;
use crate::editing::word::Word;

/// One value of a closed set, each shown by the name its table gives its word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice<W: Word> {
    names: &'static [(&'static str, &'static str)],
    set: PhantomData<W>,
}

impl<W: Word> Choice<W> {
    pub const fn named(names: &'static [(&'static str, &'static str)]) -> Choice<W> {
        Choice { names, set: PhantomData }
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
        let found = data.as_str().and_then(W::from_word);
        found.ok_or_else(|| not_a_choice(wording, W::WORDS, data))
    }

    fn written(&self, value: &W) -> Data {
        Data::text(value.word())
    }

    fn to_plain(&self, value: &W) -> Plain {
        Plain::Text(value.word().to_string())
    }

    fn value_of(&self, plain: &Plain) -> Option<W> {
        match plain {
            Plain::Text(word) => W::from_word(word),
            _ => None,
        }
    }

    fn offered(&self) -> Offered {
        let offered = W::WORDS.iter().map(|word| Offering {
            value: Plain::Text(word.to_string()),
            shown: self.shown(word).to_string(),
        });
        Offered::Listed(offered.collect())
    }

    fn control(&self) -> Control {
        Control::Chosen
    }
}
