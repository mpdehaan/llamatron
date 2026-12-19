// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines a speech synth's sound holds: every pattern's Words in the set's order, then its instrument's own preview
//! pattern's; and where in that list each pattern's lines start, which a note's line counts from.

use llamatron_core::editing::described::HasSettings as _;

use super::{Item, Setlist};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::instrument::previews::preview_instrument;
use crate::objects::instrument::Instrument;
use crate::objects::pattern::{Pattern, WORDS};

impl Setlist {
    /// The set's patterns, in its order.
    fn patterns_in_order(&self) -> impl Iterator<Item = (&str, &Pattern)> {
        self.items(SetSectionWords::PATTERNS).iter().filter_map(|(name, item)| match item {
            Item::Pattern(pattern) => Some((name.as_str(), pattern)),
            _ => None,
        })
    }

    /// Every line an instrument's sound can be sent: each pattern's Words in the set's order, then its preview
    /// pattern's.
    pub fn words_lines(&self, instrument: &Instrument) -> Vec<String> {
        let mut lines: Vec<String> =
            self.patterns_in_order().flat_map(|(_, pattern)| pattern.get(&WORDS)).collect();
        if let Some(preview) = instrument.preview() {
            lines.extend(preview.get(&WORDS));
        }
        lines
    }

    /// Where a pattern's first line stands among the lines of `words_lines`, by its name or a preview pattern's key:
    /// the lines of the patterns before it, or every pattern's for a preview, which comes after them all.
    pub fn first_words_line(&self, pattern: &str) -> usize {
        let is_preview = preview_instrument(pattern).is_some();
        self.patterns_in_order()
            .take_while(|(name, _)| is_preview || *name != pattern)
            .map(|(_, pattern)| pattern.get(&WORDS).len())
            .sum()
    }
}
