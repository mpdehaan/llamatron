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
    VerseLoop,
    ChorusLoop,
    KickBar,
    HookRhythm,
    HookPitches,
    HookPick,
    ChorusTune,
    VerseTune,
}

impl Source {
    /// The word the source is seeded by.
    fn word(self) -> &'static str {
        match self {
            Source::Tempo => SourceWord::TEMPO,
            Source::Key => SourceWord::KEY,
            Source::VerseLoop => SourceWord::VERSE_LOOP,
            Source::ChorusLoop => SourceWord::CHORUS_LOOP,
            Source::KickBar => SourceWord::KICK_BAR,
            Source::HookRhythm => SourceWord::HOOK_RHYTHM,
            Source::HookPitches => SourceWord::HOOK_PITCHES,
            Source::HookPick => SourceWord::HOOK_PICK,
            Source::ChorusTune => SourceWord::CHORUS_TUNE,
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
}
