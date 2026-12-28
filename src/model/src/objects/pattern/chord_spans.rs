// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord that sounds under a pattern where a clip plays it: the steps it sounds on, the step its name is at, its root
//! and its notes, and how a scale spells them.

use std::ops::Range;

use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::fundamentals::chord_text::{pitch_class_name, spelled_note, ChordScale};
use crate::fundamentals::heard_chords::{chord_root_name, chord_texts, sounded_together};

/// A chord under a pattern: its steps, the step its name is at, its root in half steps above C, its notes in half steps above the root, from the
/// root up, and its symbol, none where its notes are no chord that has a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundingChord {
    steps: Range<usize>,
    name_step: usize,
    root: i64,
    notes: Vec<i64>,
    symbol: Option<&'static str>,
}

impl SoundingChord {
    /// The chord notes struck together make on some steps, each note in half steps above C: its root the root of the
    /// chord they are, the first struck where two chords fit or none does; its name at its first step.
    pub fn new(steps: Range<usize>, first: i64, struck: &[i64]) -> SoundingChord {
        let (root, symbol) = match sounded_together(struck, first) {
            Some((root, symbol)) => (root, Some(symbol)),
            None => (first, None),
        };
        let mut notes: Vec<i64> =
            struck.iter().map(|note| (note - root).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
        notes.sort_unstable();
        notes.dedup();
        let (name_step, root) = (steps.start, root.rem_euclid(HALF_STEPS_PER_OCTAVE));
        SoundingChord { steps, name_step, root, notes, symbol }
    }

    /// The same chord, its name at an earlier step, such as its bar's first.
    pub fn with_name_from(self, step: usize) -> SoundingChord {
        SoundingChord { name_step: step.min(self.steps.start), ..self }
    }

    /// The steps it sounds on.
    pub fn steps(&self) -> Range<usize> {
        self.steps.clone()
    }

    /// The steps its name is over: from the one it is at to its last.
    pub fn named_steps(&self) -> Range<usize> {
        self.name_step..self.steps.end
    }

    /// Whether a MIDI number is one of its notes, in any octave.
    pub fn has_note(&self, key: i64) -> bool {
        self.notes.contains(&(key - self.root).rem_euclid(HALF_STEPS_PER_OCTAVE))
    }

    /// Its name as a scale spells it, such as Eb; its notes' names where they are no chord that has a name.
    pub fn name(&self, scale: Option<&ChordScale>) -> String {
        match self.symbol {
            Some(symbol) => chord_texts(self.root, symbol, scale, None).0,
            None => self.note_names(scale),
        }
    }

    /// The name of its root, which its name starts with.
    pub fn root_name(&self, scale: Option<&ChordScale>) -> String {
        match self.symbol {
            Some(symbol) => chord_root_name(self.root, symbol, scale),
            None => pitch_class_name(scale, self.root),
        }
    }

    /// Whether its notes are a chord that has a name.
    pub fn is_named(&self) -> bool {
        self.symbol.is_some()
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
    const D: i64 = 2;

    fn g_major() -> Option<ChordScale> {
        ChordScale::new("G", ScaleTypeWords::MAJOR)
    }

    /// Whichever of a chord's notes is struck first, it has one name and one order of notes, spelled in the scale.
    #[test]
    fn a_chord_is_named_by_its_root_whichever_note_comes_first() {
        for first in [E_FLAT, G, B_FLAT] {
            let chord = SoundingChord::new(STEPS, first, &[B_FLAT, E_FLAT, G]);
            assert_eq!(chord.name(g_major().as_ref()), "Eb");
            assert_eq!(chord.note_names(g_major().as_ref()), "Eb G Bb");
        }
    }

    /// Notes that are no chord are shown by their names, and are still the notes that sound.
    #[test]
    fn a_note_alone_is_named_by_itself() {
        let note = SoundingChord::new(STEPS, D, &[D]);
        assert_eq!(note.name(g_major().as_ref()), "D");
        assert!(!note.is_named());
        assert!(note.has_note(D + HALF_STEPS_PER_OCTAVE));
        assert!(!note.has_note(G));
    }
}
