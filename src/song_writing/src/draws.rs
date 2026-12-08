// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's draws, each from a named source of its own under the song's seed, so that drawing one thing again (the
//! verse's chords, the kick's bar) leaves every other draw as it was (WIZ-56.7).

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_names::wizard_names::{SourceWord, SEED_JOIN};

/// A source a song draws from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Tempo,
    Key,
    Scale,
    Form,
    Kind,
    Riff,
    VerseLoop,
    PreChorusLoop,
    PreChorusChance,
    DrumDrop,
    ChorusLoop,
    BridgeLoop,
    HookRhythm,
    HookPitches,
    HookPick,
    ChorusTune,
    ChorusLines,
    VerseTune,
    PreChorusTune,
    BridgeTune,
    SoloLine,
    VerseReturns,
    KeyChange,
}

impl Source {
    /// The word the source is seeded by.
    fn word(self) -> &'static str {
        match self {
            Source::Tempo => SourceWord::TEMPO,
            Source::Key => SourceWord::KEY,
            Source::Scale => SourceWord::SCALE,
            Source::Form => SourceWord::FORM,
            Source::Kind => SourceWord::KIND,
            Source::Riff => SourceWord::RIFF,
            Source::VerseLoop => SourceWord::VERSE_LOOP,
            Source::PreChorusLoop => SourceWord::PRE_CHORUS_LOOP,
            Source::PreChorusChance => SourceWord::PRE_CHORUS_CHANCE,
            Source::DrumDrop => SourceWord::DRUM_DROP,
            Source::ChorusLoop => SourceWord::CHORUS_LOOP,
            Source::BridgeLoop => SourceWord::BRIDGE_LOOP,
            Source::PreChorusTune => SourceWord::PRE_CHORUS_TUNE,
            Source::BridgeTune => SourceWord::BRIDGE_TUNE,
            Source::SoloLine => SourceWord::SOLO_LINE,
            Source::VerseReturns => SourceWord::VERSE_RETURNS,
            Source::KeyChange => SourceWord::KEY_CHANGE,
            Source::HookRhythm => SourceWord::HOOK_RHYTHM,
            Source::HookPitches => SourceWord::HOOK_PITCHES,
            Source::HookPick => SourceWord::HOOK_PICK,
            Source::ChorusTune => SourceWord::CHORUS_TUNE,
            Source::ChorusLines => SourceWord::CHORUS_LINES,
            Source::VerseTune => SourceWord::VERSE_TUNE,
        }
    }
}

/// The song's seed, from which each source's generator is made.
#[derive(Clone, Copy, Debug)]
pub struct Draws {
    seed: i64,
}

impl Draws {
    pub fn new(seed: i64) -> Draws {
        Draws { seed }
    }

    /// A generator for one source, the same for the same seed and source every time.
    pub fn from(&self, source: Source) -> MersenneTwister {
        let text = [self.seed.to_string().as_str(), source.word()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }

    /// A generator for one source in a take of its node: the first take is the source's own generator, and each later
    /// take another, the same for the same seed, source and take every time.
    pub fn from_take(&self, source: Source, take: u32) -> MersenneTwister {
        if take == 0 {
            return self.from(source);
        }
        let seed = self.seed.to_string();
        let take = take.to_string();
        let text = [seed.as_str(), source.word(), take.as_str()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }
}
