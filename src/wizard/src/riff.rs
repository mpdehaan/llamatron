// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The riff, written first where a style's first hook is a riff or a groove (WIZ-59.54; Everett, *The Foundations of
//! Rock*, the riff as hook; Danielsen, *Presence and Pleasure*, the groove as hook): a one-bar figure of hits over the
//! home chord, which the player's accompaniment moves onto each chord as it moves any way of playing, so that the riff
//! follows the chords and a person could write the same by hand. Its rhythm is drawn from the kind's cells, each
//! starting on the one and leaving gaps, and its tones from the kind's vocabulary, the one struck hardest. The tune's
//! notes that would land on the riff's hits move into its gaps.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};

use crate::band::{Hit, Job, Tone};
use crate::chart::Part;
use crate::subgenre::TICKS_IN_A_BAR;
use crate::touch::Touch;

/// The parts a riff's carrier plays its riff in, in place of its way of playing.
pub const RIFF_PARTS: [Part; 3] = [Part::Intro, Part::Verse, Part::Chorus];

/// The kind of a style's riff: what it is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiffKind {
    /// A guitar riff of roots, power chords and the flat seventh, with gaps: hard rock, the riff blues.
    GuitarRiff,
    /// A keyboard figure of the chord's notes, clipped: new wave.
    KeyboardFigure,
    /// A bass groove of roots, octaves and the seventh, locked to the kick: funk.
    BassGroove,
    /// Octaves in eighths on the bass: disco.
    OctaveBass,
}

/// A style's riff: the player who carries it, and its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiffStyle {
    pub job: Job,
    pub kind: RiffKind,
}

/// A riff: its hits over the home chord, a bar long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Riff {
    pub hits: Vec<Hit>,
}

/// Rhythm cells: each hit's start and length in eighths, the first on the one.
type Cell = &'static [(usize, usize)];

const GUITAR_CELLS: [Cell; 4] = [
    &[(0, 1), (1, 1), (3, 1), (4, 2), (7, 1)],
    &[(0, 2), (2, 1), (3, 1), (6, 2)],
    &[(0, 1), (1, 1), (2, 1), (4, 1), (5, 1), (6, 2)],
    &[(0, 3), (3, 1), (4, 1), (6, 1)],
];
const KEYBOARD_CELLS: [Cell; 3] = [
    &[(0, 1), (2, 1), (3, 1), (5, 1), (6, 1)],
    &[(0, 1), (1, 1), (3, 1), (4, 1), (6, 1)],
    &[(0, 2), (3, 1), (4, 2), (7, 1)],
];
const BASS_GROOVE_CELLS: [Cell; 3] = [
    &[(0, 2), (3, 1), (4, 1), (6, 1)],
    &[(0, 1), (2, 1), (3, 1), (5, 1), (7, 1)],
    &[(0, 2), (2, 1), (5, 1), (6, 1)],
];
const OCTAVE_CELLS: [Cell; 1] = [&[
    (0, 1),
    (1, 1),
    (2, 1),
    (3, 1),
    (4, 1),
    (5, 1),
    (6, 1),
    (7, 1),
]];

/// Each kind's tones after the first hit, which is the root: drawn for each hit.
const GUITAR_TONES: [Tone; 5] = [
    Tone::Power,
    Tone::Root,
    Tone::Seventh,
    Tone::Fifth,
    Tone::Octave,
];
const KEYBOARD_TONES: [Tone; 4] = [Tone::Fifth, Tone::Octave, Tone::Third, Tone::Root];
const BASS_GROOVE_TONES: [Tone; 4] = [Tone::Octave, Tone::Seventh, Tone::Fifth, Tone::Root];
/// Octave bass alternates the root and its octave.
const OCTAVE_TONES: [Tone; 2] = [Tone::Root, Tone::Octave];

impl RiffKind {
    fn cells(self) -> &'static [Cell] {
        match self {
            RiffKind::GuitarRiff => &GUITAR_CELLS,
            RiffKind::KeyboardFigure => &KEYBOARD_CELLS,
            RiffKind::BassGroove => &BASS_GROOVE_CELLS,
            RiffKind::OctaveBass => &OCTAVE_CELLS,
        }
    }

    fn tones(self) -> &'static [Tone] {
        match self {
            RiffKind::GuitarRiff => &GUITAR_TONES,
            RiffKind::KeyboardFigure => &KEYBOARD_TONES,
            RiffKind::BassGroove => &BASS_GROOVE_TONES,
            RiffKind::OctaveBass => &OCTAVE_TONES,
        }
    }
}

/// A riff of a style, drawn: a cell, the root struck hard on the one, each later hit's tone drawn (the octave bass's
/// taken in turn), struck plainly.
pub fn drawn_riff(style: RiffStyle, generator: &mut MersenneTwister) -> Riff {
    let cell = *generator.choice(style.kind.cells());
    let tones = style.kind.tones();
    let hits = cell
        .iter()
        .enumerate()
        .map(|(place, (at, eighths))| Hit {
            at: *at,
            eighths: *eighths,
            tone: tone_at(style.kind, tones, place, generator),
            touch: if place == 0 {
                Touch::Accent
            } else {
                Touch::Plain
            },
        })
        .collect();
    Riff { hits }
}

fn tone_at(kind: RiffKind, tones: &[Tone], place: usize, generator: &mut MersenneTwister) -> Tone {
    if kind == RiffKind::OctaveBass {
        return tones[place % tones.len()];
    }
    if place == 0 {
        return Tone::Root;
    }
    *generator.choice(tones)
}

impl Riff {
    /// Whether the riff strikes at a tick of its bar.
    fn strikes_at(&self, tick: usize) -> bool {
        self.hits
            .iter()
            .any(|hit| hit.at * TICKS_IN_AN_EIGHTH == tick)
    }

    /// A tune with each note that would start on one of the riff's hits moved to the nearest later eighth of the same
    /// half bar the riff leaves free, where there is one; each note then held only until the next one starts, the last
    /// until the tune's end.
    pub fn tune_in_gaps(&self, tune: &[TuneNote]) -> Vec<TuneNote> {
        let tune_end = tune.iter().map(|note| note.end()).max().unwrap_or(0);
        let mut notes: Vec<TuneNote> = tune
            .iter()
            .map(|note| TuneNote {
                start: self.free_start(note.start),
                ..*note
            })
            .collect();
        notes.sort_by_key(|note| note.start);
        notes.dedup_by_key(|note| note.start);
        let ends: Vec<usize> = notes
            .iter()
            .skip(1)
            .map(|note| note.start)
            .chain([tune_end])
            .collect();
        for (note, end) in notes.iter_mut().zip(ends) {
            note.length = note.length.min(end.saturating_sub(note.start)).max(1);
        }
        notes
    }

    /// The tick a note starting at a tick moves to: itself where the riff leaves it free, else the nearest later
    /// eighth of its half bar that the riff leaves free, else itself.
    fn free_start(&self, start: usize) -> usize {
        let in_bar = start % TICKS_IN_A_BAR;
        if !self.strikes_at(in_bar) {
            return start;
        }
        let half_bar = TICKS_IN_A_BAR / 2;
        let half_end = (in_bar / half_bar + 1) * half_bar;
        (in_bar + TICKS_IN_AN_EIGHTH..half_end)
            .step_by(TICKS_IN_AN_EIGHTH)
            .find(|tick| !self.strikes_at(*tick))
            .map_or(start, |tick| start - in_bar + tick)
    }
}
