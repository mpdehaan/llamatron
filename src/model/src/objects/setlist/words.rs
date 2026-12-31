// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines that a speech synth's sound can say: every pattern's Words in the set's order, then its instrument's Preview
//! words; and where each pattern's lines start among them, or its words under Note trigger.

use std::ops::Range;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;

use super::{Item, Setlist};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::instrument::sound::Sound;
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

    /// Every line an instrument's sound can be sent: each pattern's Words in the set's order, then its Preview words; none
    /// where its sound says none.
    pub fn words_lines(&self, instrument: &Instrument) -> Vec<String> {
        let Some(preview) = instrument.spoken_preview() else { return Vec::new() };
        let of_patterns = self.patterns_in_order().flat_map(|(_, pattern)| pattern.get(&WORDS));
        of_patterns.chain(preview.get(&WORDS)).collect()
    }

    /// How many pieces a cue makes of the lines before those of a pattern among `words_lines`.
    pub fn first_words_line(&self, pattern: &str, cue: SpeechCue) -> usize {
        self.count_pieces(cue, |name| name != pattern)
    }

    /// How many pieces a cue makes of the Words of the patterns before the first that is not counted.
    fn count_pieces(&self, cue: SpeechCue, is_counted: impl Fn(&str) -> bool) -> usize {
        let counted = self.patterns_in_order().take_while(|(name, _)| is_counted(name));
        counted.map(|(_, pattern)| pieces_of(pattern, cue)).sum()
    }

    /// How many pieces a cue makes of a pattern's Words, by its name; none for a name no pattern has.
    pub fn words_line_count(&self, pattern: &str, cue: SpeechCue) -> usize {
        self.pattern(pattern).map_or(0, |found| pieces_of(found, cue))
    }

    /// The places of the pieces of an instrument's Preview words among the pieces its sound's cue makes of
    /// `words_lines`; empty where it has no Preview words, or its sound says none.
    pub fn preview_words_lines(&self, instrument: &Instrument) -> Range<usize> {
        let cue = Sound::of(instrument).speech_cue();
        let first = self.count_pieces(cue, |_| true);
        let count = instrument.spoken_preview().map_or(0, |preview| pieces_of(&preview, cue));
        first..first + count
    }
}

/// How many pieces a cue makes of a pattern's Words: its lines, or their words.
fn pieces_of(pattern: &Pattern, cue: SpeechCue) -> usize {
    cue.pieces(&pattern.get(&WORDS)).len()
}
