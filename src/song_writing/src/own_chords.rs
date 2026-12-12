// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's own chords (WIZ-59.63): for each kind of section, the chords chosen bar by bar, every section of the kind
//! playing them at the same bar, the bars left unchosen keeping the style's. The tunes are written over the same
//! chords, so that they follow them.

use llamatron_music_theory::numeral::{
    Numeral, FLAT_III, FLAT_VI, FLAT_VII, I, II, III, IV, MINOR_IV, V, VI, VII,
};

use crate::chart::SectionKind;

/// The chords a person may choose for a bar: the key's own on each degree, then the four borrowed from the minor key.
pub const CHORD_CHOICES: [Numeral; 11] =
    [I, II, III, IV, V, VI, VII, FLAT_III, MINOR_IV, FLAT_VI, FLAT_VII];

/// A person's chords, by kind of section, each a bar's chord or None where the style's stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChosenChords {
    by_part: Vec<(SectionKind, Vec<Option<Numeral>>)>,
}

impl ChosenChords {
    /// The chords a person chose for a kind of section, bar by bar; empty where none.
    pub fn of(&self, part: SectionKind) -> &[Option<Numeral>] {
        self.by_part
            .iter()
            .find(|(each, _)| *each == part)
            .map_or(&[], |(_, chords)| chords.as_slice())
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style.
    pub(crate) fn set(&mut self, part: SectionKind, bar: usize, chord: Option<Numeral>) {
        if !self.by_part.iter().any(|(each, _)| *each == part) {
            self.by_part.push((part, Vec::new()));
        }
        let Some((_, chords)) = self.by_part.iter_mut().find(|(each, _)| *each == part) else {
            return;
        };
        if chords.len() <= bar {
            chords.resize(bar + 1, None);
        }
        chords[bar] = chord;
    }

    /// A section's chords with its kind's chosen chords laid over them, bar by bar.
    pub(crate) fn over_section(&self, part: SectionKind, chords: &mut [Numeral]) {
        for (chord, chosen) in chords.iter_mut().zip(self.of(part)) {
            *chord = chosen.unwrap_or(*chord);
        }
    }
}
