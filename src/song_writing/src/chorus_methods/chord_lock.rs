// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus locks onto its chords (WIZ-59.61; Temperley, "The Melodic-Harmonic 'Divorce' in Rock": the verse floats,
//! the chorus locks back on): each long note of a chorus line, a beat or longer, is a tone of the chord under it. The
//! line is chosen so as it is written, among the operations its role offers or by drawing it again, and is never
//! nudged afterward. A line's last note is left to its ending, which its structure sets.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, TuneNote};

use crate::chorus_methods::lines::tones_at;

/// The shortest note that is long: a beat.
const LONG_NOTE: usize = eighths(2);
/// How many times a new line is drawn at most to find one whose long notes lie on its chords.
const MOST_DRAWS: usize = 16;

/// Whether a structure's lines lock onto their chords or float over them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordLock {
    Locked,
    Floating,
}

/// How many long notes of a line, its last aside, are not tones of the chord under them.
pub fn long_notes_off_chords(line: &[TuneNote], chords: &[Numeral]) -> usize {
    let Some((_, before_the_last)) = line.split_last() else {
        return 0;
    };
    before_the_last
        .iter()
        .filter(|note| note.length >= LONG_NOTE)
        .filter(|note| !tones_at(chords, note.start).contains(&note.degree()))
        .count()
}

impl ChordLock {
    /// A new line, where its structure locks onto the chords the best of a few draws by how many of its long notes miss
    /// (fewest first, the earliest among equals), stopping at one that misses none; the first draw where it floats.
    pub fn drawn(
        self,
        misses: impl Fn(&[TuneNote]) -> usize,
        generator: &mut MersenneTwister,
        mut draw: impl FnMut(&mut MersenneTwister) -> Vec<TuneNote>,
    ) -> Vec<TuneNote> {
        let first = draw(generator);
        if self == ChordLock::Floating {
            return first;
        }
        let mut best = BestLine::of(first, &misses);
        let mut draws = 1;
        while best.missed > 0 && draws < MOST_DRAWS {
            best = best.or(draw(generator), &misses);
            draws += 1;
        }
        best.line
    }
}

/// The best line drawn so far, and how many of its long notes miss their chords.
struct BestLine {
    line: Vec<TuneNote>,
    missed: usize,
}

impl BestLine {
    fn of(line: Vec<TuneNote>, misses: &impl Fn(&[TuneNote]) -> usize) -> BestLine {
        let missed = misses(&line);
        BestLine { line, missed }
    }

    /// The better of this and a new line: the new one only where it misses fewer.
    fn or(self, line: Vec<TuneNote>, misses: &impl Fn(&[TuneNote]) -> usize) -> BestLine {
        let drawn = BestLine::of(line, misses);
        if drawn.missed < self.missed {
            drawn
        } else {
            self
        }
    }
}
