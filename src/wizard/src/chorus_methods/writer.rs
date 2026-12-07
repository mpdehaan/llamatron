// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a chorus's writer supplies: the hook, an answer to it, and new notes on a given rhythm. The line plan decides
//! which line is which and how each ends; the writer only invents notes. Each line's notes start at the line's first
//! eighth.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

/// A rhythm: each note's start and length in eighths from the line's start.
pub type Rhythm = Vec<(usize, usize)>;

/// A line to fill with new notes: its rhythm, the step its first note starts near, and its chords.
pub struct NewNotes<'a> {
    pub rhythm: &'a [(usize, usize)],
    pub from: i64,
    pub chords: &'a [Numeral],
}

pub trait Writer {
    /// The hook, over a line's chords.
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote>;

    /// A line answering the hook, differing from it in where it starts, its direction, its busyness or its height.
    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote>;

    /// New notes on a rhythm.
    fn notes_on(&self, line: &NewNotes<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote>;
}

/// A line's rhythm.
pub fn rhythm_of(notes: &[TuneNote]) -> Rhythm {
    notes.iter().map(|note| (note.start, note.length)).collect()
}
