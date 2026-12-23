// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's draws, each from a named source of its own under the song's seed, so that drawing one thing again (the
//! verse's chords, the kick's bar) leaves every other draw as it was (WIZ-56.7).

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};

use crate::constants::wizard::{SourceWord, SEED_JOIN};

/// A source a song draws from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DrawSource {
    Tempo,
    Key,
    Scale,
    Form,
    SongType,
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

impl DrawSource {
    /// The word the source is seeded by.
    fn word(self) -> &'static str {
        match self {
            DrawSource::Tempo => SourceWord::TEMPO,
            DrawSource::Key => SourceWord::KEY,
            DrawSource::Scale => SourceWord::SCALE,
            DrawSource::Form => SourceWord::FORM,
            DrawSource::SongType => SourceWord::SONG_TYPE,
            DrawSource::Riff => SourceWord::RIFF,
            DrawSource::VerseLoop => SourceWord::VERSE_LOOP,
            DrawSource::PreChorusLoop => SourceWord::PRE_CHORUS_LOOP,
            DrawSource::PreChorusChance => SourceWord::PRE_CHORUS_CHANCE,
            DrawSource::DrumDrop => SourceWord::DRUM_DROP,
            DrawSource::ChorusLoop => SourceWord::CHORUS_LOOP,
            DrawSource::BridgeLoop => SourceWord::BRIDGE_LOOP,
            DrawSource::PreChorusTune => SourceWord::PRE_CHORUS_TUNE,
            DrawSource::BridgeTune => SourceWord::BRIDGE_TUNE,
            DrawSource::SoloLine => SourceWord::SOLO_LINE,
            DrawSource::VerseReturns => SourceWord::VERSE_RETURNS,
            DrawSource::KeyChange => SourceWord::KEY_CHANGE,
            DrawSource::HookRhythm => SourceWord::HOOK_RHYTHM,
            DrawSource::HookPitches => SourceWord::HOOK_PITCHES,
            DrawSource::HookPick => SourceWord::HOOK_PICK,
            DrawSource::ChorusTune => SourceWord::CHORUS_TUNE,
            DrawSource::ChorusLines => SourceWord::CHORUS_LINES,
            DrawSource::VerseTune => SourceWord::VERSE_TUNE,
        }
    }
}

/// The song's seed, from which each source's generator is made.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeededPicks {
    seed: i64,
}

impl SeededPicks {
    pub(crate) fn new(seed: i64) -> SeededPicks {
        SeededPicks { seed }
    }

    /// A generator for one source, the same for the same seed and source every time.
    pub(crate) fn from(&self, source: DrawSource) -> MersenneTwister {
        let text = [self.seed.to_string().as_str(), source.word()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }

    /// A generator for one source in a take of its node: the first take is the source's own generator, and each later
    /// take another, the same for the same seed, source and take every time.
    pub(crate) fn for_take(&self, source: DrawSource, take: u32) -> MersenneTwister {
        if take == 0 {
            return self.from(source);
        }
        let seed = self.seed.to_string();
        let take = take.to_string();
        let text = [seed.as_str(), source.word(), take.as_str()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }
}
