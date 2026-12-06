// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's chords, a chord to a bar (WIZ-16): the verse, pre-chorus, chorus and bridge each repeat their own
//! loop, the intro the chorus's, the solo the verse's; a section that leads into a chorus ends on the approach chord,
//! so that the chorus arrives at home; the ending holds the home chord.

use llamatron_music_theory::numeral::{Numeral, I};

use crate::chart::Part;
use crate::subgenre::ChordLoop;

/// The loops a song's sections draw on, and the chord that sets a chorus up.
pub struct Loops {
    pub verse: &'static ChordLoop,
    pub pre_chorus: &'static ChordLoop,
    pub chorus: &'static ChordLoop,
    pub bridge: &'static ChordLoop,
    pub approach: Numeral,
}

/// A section's chords, a bar each, and the chord it ends on where the next section is a chorus.
pub fn chords_of(part: Part, bars: usize, next: Option<Part>, loops: &Loops) -> Vec<Numeral> {
    let mut chords: Vec<Numeral> = match part {
        Part::Intro | Part::Chorus => repeated(loops.chorus, bars),
        Part::Verse | Part::Solo => repeated(loops.verse, bars),
        Part::PreChorus => repeated(loops.pre_chorus, bars),
        Part::Bridge => repeated(loops.bridge, bars),
        Part::Ending => vec![I; bars],
    };
    let leads_into_chorus = next == Some(Part::Chorus) && part != Part::Chorus;
    if let Some(last) = chords.last_mut().filter(|_| leads_into_chorus) {
        *last = loops.approach;
    }
    chords
}

/// A loop repeated to fill a number of bars.
fn repeated(chord_loop: &ChordLoop, bars: usize) -> Vec<Numeral> {
    chord_loop.iter().copied().cycle().take(bars).collect()
}
