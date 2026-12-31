// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A keys/band style over a clip of chords and single notes: the figure while a chord is down, and the clip's own single
//! notes as they are written.

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::AccompanimentStyle;

use super::tests::{heard, place, style_settings, Heard};
use super::*;
use crate::generators::accompaniment::testing::Written::{Chord, ChordPast, Note, Rest};
use crate::generators::accompaniment::testing::{
    c_in, clip_written, Written, C_TRIAD, F_TRIAD, MIDDLE_OCTAVE, SIXTEENTHS, WRITTEN_LOUDNESS,
};

/// A strike: its start and its length in sixteenths, and its notes in half steps above a C.
pub(super) type Struck = (i128, i128, &'static [i64]);

/// A clip that a style plays: what is written in it, and what two styles play of it.
struct LickRow {
    name: &'static str,
    written: &'static [Written],
    walking_bass: &'static [Struck],
    boom_chick: &'static [Struck],
}

const LICK_ROWS: &[LickRow] = &[
    LickRow {
        name: "a chord alone is the figure for as long as it lasts",
        written: &[Chord(C_TRIAD, 16)],
        walking_bass: &[(0, 4, &[0]), (4, 4, &[4]), (8, 4, &[7]), (12, 4, &[9])],
        boom_chick: &[(0, 4, &[-12]), (4, 2, C_TRIAD), (8, 4, &[-5]), (12, 2, C_TRIAD)],
    },
    LickRow {
        name: "after a lick the figure of the same chord continues from its place in the bar",
        written: &[Chord(C_TRIAD, 4), Note(12, 4), Chord(C_TRIAD, 8)],
        walking_bass: &[(0, 4, &[0]), (4, 4, &[12]), (8, 4, &[7]), (12, 4, &[9])],
        boom_chick: &[(0, 4, &[-12]), (4, 4, &[12]), (8, 4, &[-5]), (12, 2, C_TRIAD)],
    },
    LickRow {
        name:
            "a lick at the end of a bar leads into the next chord with no note of the figure's own",
        written: &[Chord(C_TRIAD, 12), Note(2, 2), Note(4, 2), Chord(F_TRIAD, 16)],
        walking_bass: &[
            (0, 4, &[0]),
            (4, 4, &[4]),
            (8, 4, &[7]),
            (12, 2, &[2]),
            (14, 2, &[4]),
            (16, 4, &[5]),
            (20, 4, &[9]),
            (24, 4, &[12]),
            (28, 4, &[1]),
        ],
        boom_chick: &[
            (0, 4, &[-12]),
            (4, 2, C_TRIAD),
            (8, 4, &[-5]),
            (12, 2, &[2]),
            (14, 2, &[4]),
            (16, 4, &[-7]),
            (20, 2, F_TRIAD),
            (24, 4, &[0]),
            (28, 2, F_TRIAD),
        ],
    },
    LickRow {
        name: "a clip of single notes is as it is written",
        written: &[Note(0, 16), Note(5, 8), Rest(4), Note(7, 4)],
        walking_bass: &[(0, 16, &[0]), (16, 8, &[5]), (28, 4, &[7])],
        boom_chick: &[(0, 16, &[0]), (16, 8, &[5]), (28, 4, &[7])],
    },
    LickRow {
        name: "after a rest the figure of the same chord starts again",
        written: &[Chord(C_TRIAD, 4), Rest(4), Chord(C_TRIAD, 8)],
        walking_bass: &[(0, 4, &[0]), (8, 4, &[0]), (12, 4, &[4])],
        boom_chick: &[(0, 4, &[-12]), (8, 4, &[-12]), (12, 2, C_TRIAD)],
    },
    LickRow {
        name: "a chord let go before the next is the figure until the next, and leads into it",
        written: &[ChordPast(C_TRIAD, 14, 16), Chord(F_TRIAD, 16)],
        walking_bass: &[
            (0, 4, &[0]),
            (4, 4, &[4]),
            (8, 4, &[7]),
            (12, 4, &[6]),
            (16, 4, &[5]),
            (20, 4, &[9]),
            (24, 4, &[12]),
            (28, 4, &[1]),
        ],
        boom_chick: &[
            (0, 4, &[-12]),
            (4, 2, C_TRIAD),
            (8, 4, &[-5]),
            (12, 2, C_TRIAD),
            (16, 4, &[-7]),
            (20, 2, F_TRIAD),
            (24, 4, &[0]),
            (28, 2, F_TRIAD),
        ],
    },
    LickRow {
        name: "after a lick that ends between two beats the figure is back on the next beat",
        written: &[Chord(C_TRIAD, 4), Note(2, 1), Rest(3), Chord(C_TRIAD, 8)],
        walking_bass: &[(0, 4, &[0]), (4, 1, &[2]), (8, 4, &[7]), (12, 4, &[9])],
        boom_chick: &[(0, 4, &[-12]), (4, 1, &[2]), (8, 4, &[-5]), (12, 2, C_TRIAD)],
    },
    LickRow {
        name: "under a new chord between two beats the figure starts on the chord itself",
        written: &[Chord(C_TRIAD, 6), Chord(F_TRIAD, 10)],
        walking_bass: &[(0, 2, &[0]), (2, 4, &[4]), (6, 4, &[5]), (10, 2, &[9]), (12, 4, &[1])],
        boom_chick: &[
            (0, 4, &[-12]),
            (4, 2, C_TRIAD),
            (6, 4, &[-7]),
            (10, 2, F_TRIAD),
            (14, 2, &[0]),
        ],
    },
];

fn played_parts(style: AccompanimentStyle, written: &[Written]) -> Vec<ClipEvent> {
    let keys_band = KeysBand::from_settings(&style_settings(Some(style)), &place());
    let clip = keys_band.generate(&clip_written(written)).expect("the clip plays");
    parts_of(&clip.sounds)
}

pub(super) fn above_middle_c(struck: &[Struck]) -> Vec<Heard> {
    let c = c_in(MIDDLE_OCTAVE).midi;
    let pitches = |above: &[i64]| above.iter().map(|steps| c + steps).collect();
    struck.iter().map(|(start, lasts, above)| (*start, *lasts, pitches(above))).collect()
}

#[test]
fn a_figure_plays_while_a_chord_is_down_and_single_notes_as_they_are_written() {
    for row in LICK_ROWS {
        let styles = [
            (AccompanimentStyle::WalkingBass, row.walking_bass),
            (AccompanimentStyle::BoomChick, row.boom_chick),
        ];
        for (style, expected) in styles {
            let played = heard(&played_parts(style, row.written));
            assert_eq!(played, above_middle_c(expected), "{style:?}: {}", row.name);
        }
    }
}

/// A chord written for a bar, and the notes that a style strikes of it.
struct StruckChordRow {
    name: &'static str,
    style: AccompanimentStyle,
    written: &'static [i64],
    struck: &'static [i64],
}

const STRUCK_CHORD_ROWS: &[StruckChordRow] = &[
    StruckChordRow {
        name: "a ninth chord, its ninth over the octave",
        style: AccompanimentStyle::ChordWholeNotes,
        written: &[0, 2, 4, 7, 10],
        struck: &[0, 4, 7, 10, 14],
    },
    StruckChordRow {
        name: "a sixth chord, with no root doubled over it",
        style: AccompanimentStyle::ShortBeatChords,
        written: &[0, 4, 7, 9],
        struck: &[0, 4, 7, 9],
    },
    StruckChordRow {
        name: "a chord with no third",
        style: AccompanimentStyle::ChordWholeNotes,
        written: &[0, 7],
        struck: &[0, 7],
    },
];

#[test]
fn a_struck_chord_is_all_the_notes_that_it_is_written_with_and_no_other() {
    let c = c_in(MIDDLE_OCTAVE).midi;
    for row in STRUCK_CHORD_ROWS {
        let written = clip_written(&[Chord(row.written, SIXTEENTHS)]);
        let keys_band = KeysBand::from_settings(&style_settings(Some(row.style)), &place());
        let played = keys_band.generate(&written).expect("the clip plays");
        let struck: Vec<i64> = row.struck.iter().map(|steps| c + steps).collect();
        for (_, _, pitches) in heard(&parts_of(&played.sounds)) {
            assert_eq!(pitches, struck, "{}", row.name);
        }
    }
}

/// A bar of C with a run of sixteenths at the end of it, and a bar of F; how many sixteenths the chord lasts before the
/// run; and the run's notes.
const RUN_STARTS: i128 = 12;
const CHORD_AND_RUN: &[Written] =
    &[Chord(C_TRIAD, RUN_STARTS), Note(2, 1), Note(3, 1), Note(4, 2), Chord(F_TRIAD, 16)];
const RUN: &[Struck] = &[(12, 1, &[2]), (13, 1, &[3]), (14, 2, &[4])];

#[test]
fn every_style_plays_each_single_note_at_its_time_its_length_and_its_loudness() {
    for &style in AccompanimentStyle::ALL {
        let run_ends = Rational::whole(1);
        let run_starts = Rational::new(RUN_STARTS, SIXTEENTHS);
        let run: Vec<ClipEvent> = played_parts(style, CHORD_AND_RUN)
            .into_iter()
            .filter(|part| part.is_note() && run_starts <= part.start && part.start < run_ends)
            .collect();
        assert_eq!(heard(&run), above_middle_c(RUN), "{style:?}");
        let loudness = run.iter().filter_map(ClipEvent::loudness);
        assert!(loudness.eq([WRITTEN_LOUDNESS; RUN.len()]), "{style:?}");
    }
}

/// Two bars that the figure of the first bar plays over: a chord and a single note, then F with a run before its end.
const FIRST_BAR_AND_RUN: &[Written] =
    &[Chord(C_TRIAD, 8), Note(12, 8), Chord(F_TRIAD, 12), Note(2, 4)];
const FIRST_BAR_REPEATED: &[Struck] =
    &[(0, 8, C_TRIAD), (8, 8, &[12]), (16, 8, F_TRIAD), (24, 4, &[17]), (28, 4, &[2])];

#[test]
fn an_ostinato_repeats_the_first_bar_under_each_later_chord_and_leaves_later_single_notes() {
    let played = heard(&played_parts(AccompanimentStyle::Ostinato, FIRST_BAR_AND_RUN));
    assert_eq!(played, above_middle_c(FIRST_BAR_REPEATED));
}
