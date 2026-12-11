// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices and ranges an object's rows offer, made from its schema's description of a setting or from names the
//! set holds, each choice shown by its name.

use llamatron_core::editing::allowed::{AllowedValues, ShownChoice};
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::spoken::as_words;

use crate::file::constants::file_format::{SetSectionWords, VISUALIZER_NAMES};
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::named_choice::shown_name_of;
use crate::objects::setlist::Setlist;
use crate::schema::tables::settings::{self as tables, Described};
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// How a choice of the file's words shows on a page.
#[derive(Clone, Copy)]
pub(crate) enum ChoiceNaming {
    AsWritten,
    Words,
    Named(fn(&str) -> Option<&'static str>),
}

impl ChoiceNaming {
    fn shown(self, word: &str) -> String {
        match self {
            ChoiceNaming::AsWritten => word.to_string(),
            ChoiceNaming::Words => as_words(word),
            ChoiceNaming::Named(name_of) => name_of(word).map_or(word.to_string(), str::to_string),
        }
    }
}

/// One choice of a word, shown by its name.
pub(crate) fn choice_of(word: &str, names: ChoiceNaming) -> ShownChoice {
    ShownChoice { value: PlainValue::Text(word.to_string()), shown: names.shown(word) }
}

/// Choices of names shown as they are written.
pub(crate) fn plain_choices<N: AsRef<str>>(names: &[N]) -> Vec<ShownChoice> {
    names.iter().map(|name| choice_of(name.as_ref(), ChoiceNaming::AsWritten)).collect()
}

/// The set's scales, by name, in the set's order.
pub(crate) fn scale_choices(set: &Setlist) -> Vec<ShownChoice> {
    let scales = set.items(SetSectionWords::SCALES);
    plain_choices(&scales.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>())
}

/// The factory grooves, then the set's own.
pub(crate) fn groove_choices(set: &Setlist) -> Vec<ShownChoice> {
    let own = set.items(SetSectionWords::GROOVES).iter().map(|(name, _)| name.as_str());
    plain_choices(&FACTORY_GROOVE_NAMES.iter().copied().chain(own).collect::<Vec<_>>())
}

/// Every visualizer, each shown by its name.
pub(crate) fn visualizer_choices() -> Vec<ShownChoice> {
    let named = ChoiceNaming::Named(shown_name_of::<Visualizer>);
    VISUALIZER_NAMES.iter().map(|name| choice_of(name, named)).collect()
}

/// The choices of the file's words a setting's description allows, in its order, each shown by its name.
pub(crate) fn described_choices(described: &Described, names: ChoiceNaming) -> Vec<ShownChoice> {
    let Described::Choice { choices, .. } = described else {
        return Vec::new();
    };
    let words = choices.iter().filter_map(|choice| match choice {
        tables::Plain::Text(word) => Some(*word),
        _ => None,
    });
    words.map(|word| choice_of(word, names)).collect()
}

/// The whole numbers a setting's description allows, every whole number where it sets no bound.
pub(crate) fn described_range<O, C>(described: &Described) -> AllowedValues<O, C> {
    match described {
        Described::WholeNumber { lowest, highest, .. } => {
            AllowedValues::Between(lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX))
        }
        _ => AllowedValues::Between(i64::MIN, i64::MAX),
    }
}
