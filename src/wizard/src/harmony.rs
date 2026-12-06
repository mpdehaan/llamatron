// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's chords, a chord to a bar: the verse and the chorus each repeat their loop, the intro plays the
//! chorus's loop so that the song opens on its main material, a verse that leads into a chorus ends on the chord that
//! sets the chorus up, and the ending holds the home chord (WIZ-16).

use llamatron_music_theory::numeral::{Numeral, I};

use crate::chart::Part;
use crate::subgenre::ChordLoop;

/// The loops a song's sections draw on, and the chord a verse ends on before a chorus.
pub struct Loops {
    pub verse: &'static ChordLoop,
    pub chorus: &'static ChordLoop,
    pub approach: Numeral,
}

/// A section's chords, given the part that follows it, where one does.
pub fn chords_of(part: Part, bars: usize, next: Option<Part>, loops: &Loops) -> Vec<Numeral> {
    let mut chords: Vec<Numeral> = match part {
        Part::Intro | Part::Chorus => repeated(loops.chorus, bars),
        Part::Verse => repeated(loops.verse, bars),
        Part::Ending => vec![I; bars],
    };
    let leads_into_chorus = next == Some(Part::Chorus) && part == Part::Verse;
    if let Some(last) = chords.last_mut().filter(|_| leads_into_chorus) {
        *last = loops.approach;
    }
    chords
}

/// A loop played round as many bars as asked.
fn repeated(chord_loop: &ChordLoop, bars: usize) -> Vec<Numeral> {
    chord_loop.iter().copied().cycle().take(bars).collect()
}
