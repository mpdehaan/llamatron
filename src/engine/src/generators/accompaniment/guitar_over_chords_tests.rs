// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a guitar plays of a clip over the chords of another track: a written chord as the chord heard, a single note as
//! it is written, and the chord heard, struck by the bar, wherever the clip has nothing written while it is down.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::choices::guitar::SingleNotes;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{SHAPE, SINGLE_NOTES};

use super::guitar_tests::{
    guitar_of, guitar_over, heard, Heard, OwnSettings, D, N, NOTHING_ELSE, POWER, U,
};
use crate::generators::accompaniment::testing::Written::{Chord, Note, Rest};
use crate::generators::accompaniment::testing::{Written, C_TRIAD, F_TRIAD};

/// A guitar that makes a power chord of each single note.
const POWER_CHORDS: OwnSettings = |guitar| {
    guitar.set(&SHAPE, Some(true)).expect("shaped chords");
    guitar.set(&SINGLE_NOTES, Some(SingleNotes::PowerChord)).expect("a power chord");
};

/// A bar with a stroke down on each beat, and one with a stroke on every eighth.
const ON_THE_BEATS: &[GuitarStroke] = &[D, N];
const DOWN_AND_UP: &[GuitarStroke] = &[D, U];

/// An A minor triad under the C, in half steps above it.
const A_MINOR: &[i64] = &[-3, 0, 4];
/// The other track's clips: a bar of C and a bar of F; a bar of C and a bar with no chord; half a bar each of C minor
/// and of A minor; and a bar each of C, F, A minor and C.
const C_THEN_F: &[Written] = &[Chord(C_TRIAD, 16), Chord(F_TRIAD, 16)];
const C_THEN_REST: &[Written] = &[Chord(C_TRIAD, 16), Rest(16)];
const C_MINOR_THEN_A_MINOR: &[Written] = &[Chord(&[0, 3, 7], 8), Chord(A_MINOR, 8)];
const A_CHORD_A_BAR: &[Written] =
    &[Chord(C_TRIAD, 16), Chord(F_TRIAD, 16), Chord(A_MINOR, 16), Chord(C_TRIAD, 16)];

/// A bar of strokes, the other track's clip, what the guitar's clip has written, and the notes that are heard.
struct OverChordsRow {
    name: &'static str,
    bar: &'static [GuitarStroke],
    own: OwnSettings,
    followed: &'static [Written],
    written: &'static [Written],
    heard: &'static [Heard],
}

const OVER_CHORDS: [OverChordsRow; 8] = [
    OverChordsRow {
        name: "a single note at leave is played as written, then the chords heard by the bar",
        bar: ON_THE_BEATS,
        own: NOTHING_ELSE,
        followed: C_THEN_F,
        written: &[Note(14, 8), Rest(16), Note(9, 8)],
        heard: &[
            (0, 8, 14, 100),
            (8, 4, 0, 100),
            (8, 4, 4, 100),
            (8, 4, 7, 100),
            (12, 4, 0, 100),
            (12, 4, 4, 100),
            (12, 4, 7, 100),
            (16, 4, 5, 100),
            (16, 4, 9, 100),
            (16, 4, 12, 100),
            (20, 4, 5, 100),
            (20, 4, 9, 100),
            (20, 4, 12, 100),
            (24, 8, 9, 100),
        ],
    },
    OverChordsRow {
        name: "a single note at power chord is that chord on the written note, whatever chord is heard",
        bar: &[D, N, N, N, N, N, N, N],
        own: POWER_CHORDS,
        followed: C_THEN_F,
        written: &[Note(0, 32)],
        heard: &[
            (0, 16, 0, 100),
            (0, 16, 7, 100),
            (0, 16, 12, 100),
            (16, 16, 0, 100),
            (16, 16, 7, 100),
            (16, 16, 12, 100),
        ],
    },
    OverChordsRow {
        name: "a written power chord stays a power chord, on the root of each minor chord heard",
        bar: &[D, N, N, N],
        own: NOTHING_ELSE,
        followed: C_MINOR_THEN_A_MINOR,
        written: &[Chord(POWER, 16)],
        heard: &[(0, 8, 0, 100), (0, 8, 7, 100), (8, 8, -3, 100), (8, 8, 4, 100)],
    },
    OverChordsRow {
        name: "a clip with no notes is the chords heard, by the bar",
        bar: &[D, N, N, N, U, N, N, N],
        own: NOTHING_ELSE,
        followed: C_THEN_F,
        written: &[Rest(32)],
        heard: &[
            (0, 8, 0, 100),
            (0, 8, 4, 100),
            (0, 8, 7, 100),
            (8, 8, 0, 90),
            (8, 8, 4, 90),
            (8, 8, 7, 90),
            (16, 8, 5, 100),
            (16, 8, 9, 100),
            (16, 8, 12, 100),
            (24, 8, 5, 90),
            (24, 8, 9, 90),
            (24, 8, 12, 90),
        ],
    },
    OverChordsRow {
        name: "a chord, two bars with nothing written while the chord heard changes, and a chord",
        bar: &[D, N, N, N, N, N, N, N],
        own: NOTHING_ELSE,
        followed: A_CHORD_A_BAR,
        written: &[Chord(C_TRIAD, 16), Rest(32), Chord(C_TRIAD, 16)],
        heard: &[
            (0, 16, 0, 100),
            (0, 16, 4, 100),
            (0, 16, 7, 100),
            (16, 16, 5, 100),
            (16, 16, 9, 100),
            (16, 16, 12, 100),
            (32, 16, -3, 100),
            (32, 16, 0, 100),
            (32, 16, 4, 100),
            (48, 16, 0, 100),
            (48, 16, 4, 100),
            (48, 16, 7, 100),
        ],
    },
    OverChordsRow {
        name: "where the other track rests, nothing is played",
        bar: ON_THE_BEATS,
        own: NOTHING_ELSE,
        followed: C_THEN_REST,
        written: &[Note(12, 12), Rest(20)],
        heard: &[(0, 12, 12, 100), (12, 4, 0, 100), (12, 4, 4, 100), (12, 4, 7, 100)],
    },
    OverChordsRow {
        name: "after a note that ends inside a cell, the chord is struck from the next cell",
        bar: DOWN_AND_UP,
        own: NOTHING_ELSE,
        followed: C_THEN_REST,
        written: &[Note(14, 9), Rest(3), Note(12, 4), Rest(16)],
        heard: &[
            (0, 9, 14, 100),
            (10, 2, 0, 90),
            (10, 2, 4, 90),
            (10, 2, 7, 90),
            (12, 4, 12, 100),
        ],
    },
    OverChordsRow {
        name: "between two notes where the bar has no stroke, nothing is struck",
        bar: ON_THE_BEATS,
        own: NOTHING_ELSE,
        followed: C_THEN_REST,
        written: &[Note(14, 2), Rest(2), Note(12, 12), Rest(16)],
        heard: &[(0, 2, 14, 100), (4, 12, 12, 100)],
    },
];

#[test]
fn single_notes_play_as_written_and_the_other_tracks_chords_are_struck_around_them() {
    for row in OVER_CHORDS {
        let mut guitar = guitar_of(row.bar, &[]);
        (row.own)(&mut guitar);
        let guitar = guitar_over(&guitar, Some(row.followed));
        assert_eq!(heard(&guitar, row.written), row.heard, "{}", row.name);
    }
}
