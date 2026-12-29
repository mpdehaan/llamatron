// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a chorus's writer supplies: the hook, an answer to it, and new notes on a given rhythm. The phrase structure
//! decides which line is which and how each ends; the writer only invents notes. Each line's notes start at the line's
//! first eighth.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, TuneNote, TICKS_IN_AN_EIGHTH};

/// A rhythm: each note's start and length in ticks from the line's start.
pub(crate) type Rhythm = Vec<(usize, usize)>;
/// The shortest note a rhythm splits in two: a quarter.
const SPLITTABLE: usize = eighths(2);

/// A line to fill with new notes: its rhythm, the step its first note starts near, and its chords.
pub struct NewLineInputs<'a> {
    pub(crate) rhythm: &'a [(usize, usize)],
    pub(crate) from: i64,
    pub(crate) chords: &'a [Numeral],
}

pub trait Writer {
    /// The hook, over a line's chords.
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote>;

    /// A line answering the hook, differing from it in where it starts, its direction, its note density or its height.
    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote>;

    /// New notes on a rhythm.
    fn notes_on(&self, line: &NewLineInputs<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote>;
}

/// A line's rhythm.
pub(crate) fn rhythm_of(notes: &[TuneNote]) -> Rhythm {
    notes.iter().map(|note| (note.start, note.length)).collect()
}

/// A rhythm with each note of a quarter or longer split in two on the eighth grid: the first part the most whole eighths
/// up to half the note, so that a dotted quarter becomes an eighth and a quarter.
pub(crate) fn split_long(rhythm: &[(usize, usize)]) -> Rhythm {
    let mut split = Vec::new();
    for (start, length) in rhythm {
        if *length < SPLITTABLE {
            split.push((*start, *length));
            continue;
        }
        let first = (length / 2 / TICKS_IN_AN_EIGHTH).max(1) * TICKS_IN_AN_EIGHTH;
        split.push((*start, first));
        split.push((start + first, length - first));
    }
    split
}
