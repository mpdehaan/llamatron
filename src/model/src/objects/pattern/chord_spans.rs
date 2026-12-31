// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord that sounds under a pattern where a clip plays it: the steps it sounds on, its name, its root and its notes,
//! and how a scale spells them.

use std::ops::Range;

use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::fundamentals::chord_text::{pitch_class_name, spelled_note, ChordScale};
use crate::fundamentals::heard_chords::{chord_root_name, chord_texts, sounded_together};

/// A chord under a pattern: its steps, its root in half steps above C, its notes in half steps above the root, from the
/// root up, and its symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundingChord {
    steps: Range<usize>,
    root: i64,
    notes: Vec<i64>,
    symbol: &'static str,
}

impl SoundingChord {
    /// The chord notes struck together make on some steps, each note in half steps above C, its root the first struck
    /// where two chords fit; None where they are no chord that has a name.
    pub fn new(steps: Range<usize>, first: i64, struck: &[i64]) -> Option<SoundingChord> {
        let (root, symbol) = sounded_together(struck, first)?;
        let mut notes: Vec<i64> =
            struck.iter().map(|note| (note - root).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
        notes.sort_unstable();
        notes.dedup();
        let root = root.rem_euclid(HALF_STEPS_PER_OCTAVE);
        Some(SoundingChord { steps, root, notes, symbol })
    }

    /// The steps it sounds on.
    pub fn steps(&self) -> Range<usize> {
        self.steps.clone()
    }

    /// Whether another chord has its name, on whichever steps.
    pub fn is_named_as(&self, other: &SoundingChord) -> bool {
        (self.root, self.symbol) == (other.root, other.symbol)
    }

    /// Whether a MIDI number is one of its notes, in any octave.
    pub fn has_note(&self, key: i64) -> bool {
        self.notes.contains(&(key - self.root).rem_euclid(HALF_STEPS_PER_OCTAVE))
    }

    /// Its name as a scale spells it, such as Eb.
    pub fn name(&self, scale: Option<&ChordScale>) -> String {
        chord_texts(self.root, self.symbol, scale, None).0
    }

    /// The name of its root, which its name starts with.
    pub fn root_name(&self, scale: Option<&ChordScale>) -> String {
        chord_root_name(self.root, self.symbol, scale)
    }

    /// The name of its note that a MIDI number sounds in any octave: as a scale spells it where it is a note of the
    /// scale, else on the letter it has over the chord's root, such as Eb; none for a number that sounds none of its
    /// notes.
    pub fn note_name(&self, key: i64, scale: Option<&ChordScale>) -> Option<String> {
        self.has_note(key).then(|| {
            let of_scale = scale.and_then(|scale| scale.note_name(key));
            of_scale.unwrap_or_else(|| {
                let over_root = (key - self.root).rem_euclid(HALF_STEPS_PER_OCTAVE);
                spelled_note(&pitch_class_name(scale, self.root), over_root)
            })
        })
    }

    /// Its notes' names from its root up as a scale spells them, such as Eb G Bb.
    pub fn note_names(&self, scale: Option<&ChordScale>) -> String {
        let names = self.notes.iter().filter_map(|note| self.note_name(self.root + note, scale));
        names.collect::<Vec<String>>().join(SPACE)
    }
}

/// What parts two notes' names.
const SPACE: &str = " ";

#[cfg(test)]
mod tests {
    use llamatron_music_theory::constants::scales::ScaleTypeWords;

    use super::*;

    const STEPS: Range<usize> = 0..16;
    const G: i64 = 7;
    const E_FLAT: i64 = 3;
    const B_FLAT: i64 = 10;
    const C: i64 = 0;
    const D: i64 = 2;

    fn g_major() -> Option<ChordScale> {
        ChordScale::new("G", ScaleTypeWords::MAJOR)
    }

    /// Whichever of a chord's notes is struck first, it has one name and one order of notes, spelled in the scale.
    #[test]
    fn a_chord_is_named_by_its_root_whichever_note_comes_first() {
        for first in [E_FLAT, G, B_FLAT] {
            let chord = SoundingChord::new(STEPS, first, &[B_FLAT, E_FLAT, G]).expect("a chord");
            assert_eq!(chord.name(g_major().as_ref()), "Eb");
            assert_eq!(chord.note_names(g_major().as_ref()), "Eb G Bb");
            assert!(chord.has_note(G + HALF_STEPS_PER_OCTAVE) && !chord.has_note(D));
        }
    }

    /// A note alone, and notes struck together that have no name as a chord, are no chord.
    #[test]
    fn notes_with_no_name_as_a_chord_are_none() {
        for struck in [&[D][..], &[C, D]] {
            assert_eq!(SoundingChord::new(STEPS, D, struck), None, "{struck:?}");
        }
    }
}
