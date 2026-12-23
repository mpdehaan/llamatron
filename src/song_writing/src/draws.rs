// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's draws, each from a named source of its own under one of the song's two seeds, so that drawing one thing
//! again (the verse's chords, the kick's bar) leaves every other draw as it was (WIZ-56.7), and a song of other tunes
//! has the same settings.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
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
    MainStructure,
    VerseStructure,
    PreChorusStructure,
    ChorusTune,
    ChorusLines,
    VerseTune,
    PreChorusTune,
    BridgeTune,
    SoloLine,
    VerseReturns,
    KeyChange,
}

/// Each source with the word it is seeded by.
impl ClosedSet for DrawSource {
    const ALL: &'static [DrawSource] = &[
        DrawSource::Tempo,
        DrawSource::Key,
        DrawSource::Scale,
        DrawSource::Form,
        DrawSource::SongType,
        DrawSource::Riff,
        DrawSource::VerseLoop,
        DrawSource::PreChorusLoop,
        DrawSource::PreChorusChance,
        DrawSource::DrumDrop,
        DrawSource::ChorusLoop,
        DrawSource::BridgeLoop,
        DrawSource::PreChorusTune,
        DrawSource::BridgeTune,
        DrawSource::SoloLine,
        DrawSource::VerseReturns,
        DrawSource::KeyChange,
        DrawSource::HookRhythm,
        DrawSource::HookPitches,
        DrawSource::HookPick,
        DrawSource::MainStructure,
        DrawSource::VerseStructure,
        DrawSource::PreChorusStructure,
        DrawSource::ChorusTune,
        DrawSource::ChorusLines,
        DrawSource::VerseTune,
    ];
    const WORDS: &'static [&'static str] = &[
        SourceWord::TEMPO,
        SourceWord::KEY,
        SourceWord::SCALE,
        SourceWord::FORM,
        SourceWord::SONG_TYPE,
        SourceWord::RIFF,
        SourceWord::VERSE_LOOP,
        SourceWord::PRE_CHORUS_LOOP,
        SourceWord::PRE_CHORUS_CHANCE,
        SourceWord::DRUM_DROP,
        SourceWord::CHORUS_LOOP,
        SourceWord::BRIDGE_LOOP,
        SourceWord::PRE_CHORUS_TUNE,
        SourceWord::BRIDGE_TUNE,
        SourceWord::SOLO_LINE,
        SourceWord::VERSE_RETURNS,
        SourceWord::KEY_CHANGE,
        SourceWord::HOOK_RHYTHM,
        SourceWord::HOOK_PITCHES,
        SourceWord::HOOK_PICK,
        SourceWord::MAIN_STRUCTURE,
        SourceWord::VERSE_STRUCTURE,
        SourceWord::PRE_CHORUS_STRUCTURE,
        SourceWord::CHORUS_TUNE,
        SourceWord::CHORUS_LINES,
        SourceWord::VERSE_TUNE,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The sources that draw a tune's notes or the chords under it, others in each new song. Every other source draws the
/// default of a setting, the same in each new song of a set.
const TUNE_SOURCES: [DrawSource; 14] = [
    DrawSource::VerseLoop,
    DrawSource::PreChorusLoop,
    DrawSource::ChorusLoop,
    DrawSource::BridgeLoop,
    DrawSource::Riff,
    DrawSource::HookRhythm,
    DrawSource::HookPitches,
    DrawSource::HookPick,
    DrawSource::ChorusTune,
    DrawSource::ChorusLines,
    DrawSource::VerseTune,
    DrawSource::PreChorusTune,
    DrawSource::BridgeTune,
    DrawSource::SoloLine,
];

/// A song's two seeds: the one its settings' defaults are drawn from, and the one its tunes and chords are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SongSeeds {
    pub(crate) settings: i64,
    pub(crate) tunes: i64,
}

impl SongSeeds {
    /// One seed for both.
    pub(crate) fn from_one(seed: i64) -> SongSeeds {
        SongSeeds { settings: seed, tunes: seed }
    }

    /// The seeds once another subgenre is chosen: the settings' as it was, and a new one for the tunes, itself drawn
    /// from the one before it.
    pub(crate) fn for_subgenre(self, name: &str) -> SongSeeds {
        let text = [self.tunes.to_string().as_str(), name].join(SEED_JOIN);
        let tunes = MersenneTwister::new(Seed::Text(&text)).getrandbits(u32::BITS) as i64;
        SongSeeds { tunes, ..self }
    }

    /// The seed a source draws from.
    fn of(self, source: DrawSource) -> i64 {
        if TUNE_SOURCES.contains(&source) {
            self.tunes
        } else {
            self.settings
        }
    }
}

/// The song's seeds, from which each source's generator is made.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeededPicks {
    seeds: SongSeeds,
}

impl SeededPicks {
    pub(crate) fn new(seeds: SongSeeds) -> SeededPicks {
        SeededPicks { seeds }
    }

    /// The draws of the song whose tunes and chords, too, are drawn from the settings' seed: the same in each new song
    /// of a set.
    pub(crate) fn of_the_settings(&self) -> SeededPicks {
        SeededPicks::new(SongSeeds::from_one(self.seeds.settings))
    }

    /// A generator for one source, the same for the same seed and source every time.
    pub(crate) fn from(&self, source: DrawSource) -> MersenneTwister {
        let text = [self.seeds.of(source).to_string().as_str(), source.word()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }

    /// A generator for one source in a take of its node: the first take is the source's own generator, and each later
    /// take another, the same for the same seed, source and take every time.
    pub(crate) fn for_take(&self, source: DrawSource, take: u32) -> MersenneTwister {
        if take == 0 {
            return self.from(source);
        }
        let seed = self.seeds.of(source).to_string();
        let take = take.to_string();
        let text = [seed.as_str(), source.word(), take.as_str()].join(SEED_JOIN);
        MersenneTwister::new(Seed::Text(&text))
    }
}
