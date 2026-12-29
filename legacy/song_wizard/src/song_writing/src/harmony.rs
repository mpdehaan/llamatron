// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's chords, a chord to a bar (WIZ-16): the verse, pre-chorus, chorus and bridge each repeat their own
//! loop, the intro the chorus's, the solo the verse's; a section that leads into a chorus ends on the approach chord,
//! so that the chorus arrives at home; the ending holds the home chord.

use llamatron_music_theory::numeral::{Numeral, I, V};

use crate::chart::SectionKind;
use crate::own_chords::ChosenChords;
use crate::song_type::SongType;
use crate::subgenre::ChordLoop;

/// The loops a song's sections draw on, the chord that sets a chorus up, and the chords a person chose for each kind
/// of section, laid over its sections bar by bar.
pub(crate) struct Loops {
    pub(crate) verse: Vec<Numeral>,
    pub(crate) pre_chorus: Vec<Numeral>,
    pub(crate) chorus: Vec<Numeral>,
    pub(crate) bridge: Vec<Numeral>,
    pub(crate) approach: Numeral,
    pub(crate) own: ChosenChords,
}

/// A section's chords, a bar each, and the chord it ends on where the next section is a chorus; the chords a person
/// chose for its kind laid over them, the approach chord included.
pub(crate) fn chords_of(
    part: SectionKind,
    bars: usize,
    next: Option<SectionKind>,
    loops: &Loops,
) -> Vec<Numeral> {
    let mut chords: Vec<Numeral> = match part {
        SectionKind::Intro | SectionKind::Chorus => repeated(&loops.chorus, bars),
        SectionKind::Verse | SectionKind::Solo => repeated(&loops.verse, bars),
        SectionKind::PreChorus => repeated(&loops.pre_chorus, bars),
        SectionKind::Bridge => repeated(&loops.bridge, bars),
        SectionKind::Ending => vec![I; bars],
    };
    let leads_into_chorus = next == Some(SectionKind::Chorus) && part != SectionKind::Chorus;
    if let Some(last) = chords.last_mut().filter(|_| leads_into_chorus) {
        *last = loops.approach;
    }
    loops.own.over_section(part, &mut chords);
    chords
}

/// A loop repeated to fill a number of bars.
fn repeated(chord_loop: &[Numeral], bars: usize) -> Vec<Numeral> {
    chord_loop.iter().copied().cycle().take(bars).collect()
}

/// How a song's loops are drawn: by how well each fits its section's job, in a song with a chorus of its own, or by
/// their weights alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoopPick {
    ByJob,
    ByWeight,
}

impl LoopPick {
    pub(crate) fn for_song_type(song_type: SongType) -> LoopPick {
        if song_type.has_chorus() {
            LoopPick::ByJob
        } else {
            LoopPick::ByWeight
        }
    }

    /// How well a loop fits, as this way of drawing weighs it.
    pub(crate) fn fit(self, fit: fn(&ChordLoop) -> f64, chords: &ChordLoop) -> f64 {
        match self {
            LoopPick::ByJob => fit(chords),
            LoopPick::ByWeight => 1.0,
        }
    }
}

/// How much likelier a verse loop that holds no dominant chord is, and a chorus loop that starts on the home chord, and
/// how much less likely a pre-chorus loop that touches the home chord (judgment, after de Clercq 2017: verses on the
/// tonic in 47% of their bars, choruses in 39%; Nobile 2022: the verse static on the home chord, the pre-chorus moving
/// away toward the dominant, the chorus arriving).
const VERSE_WITHOUT_THE_DOMINANT: f64 = 2.0;
const CHORUS_ON_HOME: f64 = 3.0;
const PRE_CHORUS_AT_HOME: f64 = 0.25;

/// How well a verse loop fits its job in a song with a chorus: the more of its bars on the home chord the better, and
/// better without the dominant, so that the verse stays put.
pub fn verse_fit(chords: &ChordLoop) -> f64 {
    let at_home = chords.iter().filter(|chord| chord.is_home()).count() as f64;
    let share = at_home / chords.len().max(1) as f64;
    let dominant_fit = if chords.contains(&V) { 1.0 } else { VERSE_WITHOUT_THE_DOMINANT };
    (1.0 + share) * dominant_fit
}

/// How well a pre-chorus loop fits its job: away from the home chord, so that the chorus arrives there.
pub fn pre_chorus_fit(chords: &ChordLoop) -> f64 {
    if chords.contains(&I) {
        PRE_CHORUS_AT_HOME
    } else {
        1.0
    }
}

/// How well a chorus loop fits its job: starting on the home chord, the arrival.
pub fn chorus_fit(chords: &ChordLoop) -> f64 {
    if chords.first().is_some_and(|chord| chord.is_home()) {
        CHORUS_ON_HOME
    } else {
        1.0
    }
}
