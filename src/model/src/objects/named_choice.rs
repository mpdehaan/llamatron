// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A closed set of values a setting is chosen from, each knowing its word in the file and the name a page shows it by,
//! so that no list pairs the words with their names apart from the values themselves.

/// A closed set of values a setting is chosen from.
pub trait NamedChoice: Copy + 'static {
    /// Every value, in the order a page lists them.
    fn every() -> &'static [Self];

    /// The word a set's file writes the value as.
    fn word(self) -> &'static str;

    /// The name a page shows the value by.
    fn shown_name(self) -> &'static str;

    /// The value a word of the file names; None for a word no value has.
    fn named(word: &str) -> Option<Self> {
        Self::every()
            .iter()
            .copied()
            .find(|value| value.word() == word)
    }
}

/// The name a word of a closed set shows by, or the word itself where no value has it.
pub fn shown_name_or_word<T: NamedChoice>(word: &str) -> &str {
    shown_name_of::<T>(word).unwrap_or(word)
}

/// The name a word of a closed set shows by; None for a word no value has.
pub fn shown_name_of<T: NamedChoice>(word: &str) -> Option<&'static str> {
    T::named(word).map(T::shown_name)
}
