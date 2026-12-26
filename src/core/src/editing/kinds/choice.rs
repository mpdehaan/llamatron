// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One value of a closed set, each shown by its name.

use std::fmt::Debug;
use std::marker::PhantomData;

use llamatron_strings::utils::pairs::lookup;

use crate::data::Data;
use crate::editing::allowed::{KindValues, LabeledChoice as Offering};
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::not_a_choice;
use crate::editing::picker::PickerOrder;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;
use crate::editing::word::ClosedSet;

/// One value of a closed set, each shown by the name its table gives its word; the subset it offers and takes, every
/// word of its set unless its type says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceKind<W: ClosedSet, S: OfferedSubset = EveryWord> {
    names: ChoiceNames,
    set: PhantomData<(W, S)>,
}

/// The names a choice's words are shown by: a table written out, or one its owner builds once, such as from its kind's
/// formatter.
#[derive(Clone, Copy, Debug)]
enum ChoiceNames {
    Written(&'static [(&'static str, &'static str)]),
    Built(fn() -> &'static [(&'static str, &'static str)]),
}

/// Two tables of names are the same where they name the same words the same.
impl PartialEq for ChoiceNames {
    fn eq(&self, other: &ChoiceNames) -> bool {
        self.table() == other.table()
    }
}

impl Eq for ChoiceNames {}

impl ChoiceNames {
    /// Each word with the name it is shown by.
    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            ChoiceNames::Written(table) => table,
            ChoiceNames::Built(table) => table(),
        }
    }
}

/// Which of its set's words a choice offers and takes.
pub trait OfferedSubset: Copy + Debug + PartialEq + Eq + 'static {
    /// The words offered and taken, in order, from the set's words and the choice's table.
    fn words(set: &[&'static str], names: &[(&'static str, &'static str)]) -> Vec<&'static str>;
}

/// Every word of its set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EveryWord;

impl OfferedSubset for EveryWord {
    fn words(set: &[&'static str], _names: &[(&'static str, &'static str)]) -> Vec<&'static str> {
        set.to_vec()
    }
}

/// Only the words its table names, in its table's order, such as what lights a gate where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamedWords;

impl OfferedSubset for NamedWords {
    fn words(_set: &[&'static str], names: &[(&'static str, &'static str)]) -> Vec<&'static str> {
        names.iter().map(|(word, _)| *word).collect()
    }
}

impl<W: ClosedSet> ChoiceKind<W> {
    /// A choice of every word of its set, each shown by its table's name.
    pub const fn named(names: &'static [(&'static str, &'static str)]) -> ChoiceKind<W> {
        ChoiceKind { names: ChoiceNames::Written(names), set: PhantomData }
    }

    /// A choice of every word of its set, each shown by the name of a table its owner builds once, such as one whose
    /// names its kind's formatter makes.
    pub const fn built(names: fn() -> &'static [(&'static str, &'static str)]) -> ChoiceKind<W> {
        ChoiceKind { names: ChoiceNames::Built(names), set: PhantomData }
    }

    /// A choice of every word of its set, each shown as written: a set whose words are the names a person sees.
    pub const fn as_written() -> ChoiceKind<W> {
        ChoiceKind::named(&[])
    }
}

impl<W: ClosedSet> ChoiceKind<W, NamedWords> {
    /// A choice of only the words its table names, in its table's order, such as what lights a gate where it stands.
    pub const fn only_named(
        names: &'static [(&'static str, &'static str)],
    ) -> ChoiceKind<W, NamedWords> {
        ChoiceKind { names: ChoiceNames::Written(names), set: PhantomData }
    }
}

impl<W: ClosedSet, S: OfferedSubset> ChoiceKind<W, S> {
    /// The words it offers and takes, in order.
    fn words(&self) -> Vec<&'static str> {
        S::words(W::WORDS, self.names.table())
    }

    /// The name a person sees for a word; the word itself where the table names it not.
    fn shown(&self, word: &'static str) -> &'static str {
        lookup(self.names.table(), &word).copied().unwrap_or(word)
    }
}

impl<W: ClosedSet> TakesEveryValue for ChoiceKind<W> {}

impl<W: ClosedSet, S: OfferedSubset> ValueKind for ChoiceKind<W, S> {
    type Value = W;
    type Default = W;

    fn default_value(&self, default: W) -> W {
        default
    }

    fn kind_default(&self) -> W {
        W::ALL[0]
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<W, NearestValueError> {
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

    fn order(&self) -> PickerOrder {
        W::ORDER
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}
