// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each setting of keys/band mode changes in the notes of a figure.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::figure::{
    ChordNotes, FigureFollows, FigureVoicing, FollowBy, LeadIn, LowNotes, Subdivision,
};
use llamatron_model::objects::generators::keys_band::{
    CHORD_NOTES, FIGURE_BARS, FOLLOWS, HIGHEST_NOTE, LEAD_IN, LOWEST_NOTE, LOWEST_THIRD, LOW_NOTES,
    SUBDIVISION, VOICING,
};
use llamatron_model::objects::generators::{GeneratorSettings, FOLLOW_BY};

use super::lick_tests::{above_middle_c, Struck};
use super::tests::{heard, place, style_settings};
use super::KeysBand;
use crate::generators::accompaniment::testing::Written::{Chord, Note};
use crate::generators::accompaniment::testing::{
    c_in, clip_written, Written, C_TRIAD, F_TRIAD, MIDDLE_OCTAVE,
};
use crate::generators::parts::parts_of;

const C_THEN_F: &[Written] = &[Chord(C_TRIAD, 16), Chord(F_TRIAD, 16)];
const C_NINTH: &[i64] = &[0, 4, 7, 10, 14];
const D_MINOR_TRIAD: &[i64] = &[2, 5, 9];

/// Limits for a note, in half steps above the C of the clip.
const D: i64 = 2;
const G_SHARP: i64 = 8;
const A_SHARP: i64 = 10;

struct SettingRow {
    name: &'static str,
    style: AccompanimentStyle,
    written: &'static [Written],
    set: fn(&mut GeneratorSettings),
    expected: &'static [Struck],
}

fn note(above: i64) -> Option<i64> {
    Some(c_in(MIDDLE_OCTAVE).midi + above)
}

const SETTING_ROWS: &[SettingRow] = &[
    SettingRow {
        name: "a figure of two bars shortened to one repeats its first bar",
        style: AccompanimentStyle::TwoBarStabs,
        written: C_THEN_F,
        set: |settings| settings.set(&FIGURE_BARS, Some(1)).expect("a length"),
        expected: &[(0, 2, C_TRIAD), (6, 2, C_TRIAD), (16, 2, F_TRIAD), (22, 2, F_TRIAD)],
    },
    SettingRow {
        name: "in sixteenths a figure of eighths plays twice as fast",
        style: AccompanimentStyle::BassHalfNotes,
        written: C_THEN_F,
        set: |settings| {
            settings.set(&SUBDIVISION, Some(Subdivision::Sixteenths)).expect("a grid");
        },
        expected: &[
            (0, 4, &[0]),
            (4, 4, &[7]),
            (8, 4, &[0]),
            (12, 4, &[7]),
            (16, 4, &[5]),
            (20, 4, &[12]),
            (24, 4, &[5]),
            (28, 4, &[12]),
        ],
    },
    SettingRow {
        name: "a run leads along the scale into the next root",
        style: AccompanimentStyle::BassWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&LEAD_IN, Some(LeadIn::Run)).expect("a lead-in"),
        expected: &[
            (0, 10, &[0]),
            (10, 2, &[0]),
            (12, 2, &[2]),
            (14, 2, &[4]),
            (16, 10, &[5]),
            (26, 2, &[5]),
            (28, 2, &[4]),
            (30, 2, &[2]),
        ],
    },
    SettingRow {
        name: "with two notes a chord is its root and third",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&CHORD_NOTES, Some(ChordNotes::Two)).expect("a count"),
        expected: &[(0, 16, &[0, 4]), (16, 16, &[5, 9])],
    },
    SettingRow {
        name: "with a ninth a chord adds the seventh and the ninth it has",
        style: AccompanimentStyle::ChordWholeNotes,
        written: &[Chord(C_NINTH, 16), Chord(F_TRIAD, 16)],
        set: |settings| settings.set(&CHORD_NOTES, Some(ChordNotes::Ninth)).expect("a count"),
        expected: &[(0, 16, C_NINTH), (16, 16, F_TRIAD)],
    },
    SettingRow {
        name: "the nearest voicing moves each note of a chord as little as it can",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&VOICING, Some(FigureVoicing::Nearest)).expect("a voicing"),
        expected: &[(0, 16, C_TRIAD), (16, 16, &[0, 5, 9])],
    },
    SettingRow {
        name: "a figure that follows the key plays the key's chord under every chord",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&FOLLOWS, Some(FigureFollows::Key)).expect("a choice"),
        expected: &[(0, 16, C_TRIAD), (16, 16, C_TRIAD)],
    },
    SettingRow {
        name: "an ostinato that follows by half steps is moved by exact half steps",
        style: AccompanimentStyle::Ostinato,
        written: &[Note(0, 8), Note(11, 8), Chord(D_MINOR_TRIAD, 16)],
        set: |settings| settings.set(&FOLLOW_BY, Some(FollowBy::HalfSteps)).expect("a choice"),
        expected: &[(0, 8, &[0]), (8, 8, &[11]), (16, 8, &[2]), (24, 8, &[13])],
    },
    SettingRow {
        name: "without low notes a left hand is silent below the C an octave under middle C",
        style: AccompanimentStyle::BoomChick,
        written: C_THEN_F,
        set: |settings| settings.set(&LOW_NOTES, Some(LowNotes::LeftOut)).expect("a choice"),
        expected: &[
            (4, 2, C_TRIAD),
            (12, 2, C_TRIAD),
            (20, 2, F_TRIAD),
            (24, 4, &[0]),
            (28, 2, F_TRIAD),
        ],
    },
    SettingRow {
        name: "a note below the lowest note moves up an octave",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&LOWEST_NOTE, note(D)).expect("a note"),
        expected: &[(0, 16, &[4, 7, 12]), (16, 16, F_TRIAD)],
    },
    SettingRow {
        name: "a note above the highest note moves down an octave",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&HIGHEST_NOTE, note(G_SHARP)).expect("a note"),
        expected: &[(0, 16, C_TRIAD), (16, 16, &[-3, 0, 5])],
    },
    SettingRow {
        name: "a third below the lowest third moves up an octave, and no other note does",
        style: AccompanimentStyle::ChordWholeNotes,
        written: C_THEN_F,
        set: |settings| settings.set(&LOWEST_THIRD, note(A_SHARP)).expect("a note"),
        expected: &[(0, 16, &[0, 7, 16]), (16, 16, &[5, 12, 21])],
    },
];

#[test]
fn each_setting_changes_the_notes_of_a_figure() {
    for row in SETTING_ROWS {
        let mut settings = style_settings(Some(row.style));
        (row.set)(&mut settings);
        let keys_band = KeysBand::from_settings(&settings, &place(), None);
        let clip = keys_band.generate(&clip_written(row.written)).expect("the clip plays");
        assert_eq!(heard(&parts_of(&clip.sounds)), above_middle_c(row.expected), "{}", row.name);
    }
}
