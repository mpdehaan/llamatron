// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices and ranges an object's rows offer, made from its schema's description of a setting or from names the
//! set holds, each choice shown by its name.

use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::plain::Plain;
use llamatron_names::pairs::lookup;
use llamatron_strings::spoken::as_words;

use crate::schema::tables::settings::{self as tables, Described};

/// How a choice of the file's words shows on a page.
#[derive(Clone, Copy)]
pub(crate) enum Names {
    AsWritten,
    Words,
    Table(&'static [(&'static str, &'static str)]),
}

impl Names {
    fn shown(self, word: &str) -> String {
        match self {
            Names::AsWritten => word.to_string(),
            Names::Words => as_words(word),
            Names::Table(table) => {
                lookup(table, &word).map_or(word.to_string(), |name| name.to_string())
            }
        }
    }
}

/// One choice of a word, shown by its name.
pub(crate) fn choice_of(word: &str, names: Names) -> Choice {
    Choice {
        value: Plain::Text(word.to_string()),
        shown: names.shown(word),
    }
}

/// Choices of names shown as they are written.
pub(crate) fn plain_choices(names: &[String]) -> Vec<Choice> {
    names
        .iter()
        .map(|name| choice_of(name, Names::AsWritten))
        .collect()
}

/// The choices of the file's words a setting's description allows, in its order, each shown by its name.
pub(crate) fn described_choices(described: &Described, names: Names) -> Vec<Choice> {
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
pub(crate) fn described_range<O, C>(described: &Described) -> Allowed<O, C> {
    match described {
        Described::WholeNumber {
            lowest, highest, ..
        } => Allowed::Between(lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX)),
        _ => Allowed::Between(i64::MIN, i64::MAX),
    }
}
