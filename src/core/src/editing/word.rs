// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A closed set of values a choice is one of, each written in a file as its word, and the order a picker lists them in.

use crate::editing::picker::PickerOrder;

/// A closed set of values, each written in the file as its word, in the order of its table.
pub trait ClosedSet: Copy + PartialEq + 'static {
    const ALL: &'static [Self];
    /// Each value's word, at the value's place in ALL.
    const WORDS: &'static [&'static str];
    /// The order every picker lists the values in, and `[` and `]` step through them in.
    const ORDER: PickerOrder;

    /// The value's place in the table, counted from 0.
    fn index(self) -> usize {
        Self::ALL.iter().position(|each| *each == self).unwrap_or_default()
    }

    fn word(self) -> &'static str {
        Self::WORDS.get(self.index()).copied().unwrap_or_default()
    }

    /// The value a word stands for; None for a word that is none of them.
    fn from_word(word: &str) -> Option<Self> {
        let place = Self::WORDS.iter().position(|each| *each == word)?;
        Self::ALL.get(place).copied()
    }

    /// The value some places on in the table's order, back for a negative count, going round from either end to the
    /// other, as a row of choices cycles.
    fn cycle(self, by: i64) -> Self {
        let count = i64::try_from(Self::ALL.len()).unwrap_or(i64::MAX);
        let place = i64::try_from(self.index()).unwrap_or_default().saturating_add(by);
        let cycled = usize::try_from(place.rem_euclid(count.max(1))).unwrap_or_default();
        Self::ALL.get(cycled).copied().unwrap_or(self)
    }
}

/// A closed set each value of which has a few words that say what it does, as a picker says beside its name.
pub trait DescribedSet: ClosedSet {
    fn description(self) -> &'static str;

    /// What the value of a word does; None for a word that is none of them.
    fn description_of(word: &str) -> Option<&'static str> {
        Self::from_word(word).map(Self::description)
    }
}
