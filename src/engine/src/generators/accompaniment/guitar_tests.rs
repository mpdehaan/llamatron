// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a bar of strokes plays of a clip's chords and single notes: each single note at its own time and for its own
//! length, each chord by the bar's strokes and at least once.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::objects::choices::guitar::{Approach, SingleNotes};
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{
    ACCENTS, APPROACH, BAR, CELL, CHORDS_SWITCH, FADE, LET_RING, POSITION, SINGLE_NOTES, SPREAD,
    STRINGS, STROKES_SWITCH, TUNING,
};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::guitar_presets::GuitarSetup;
use llamatron_model::objects::generators::ready_bars::{ReadyBar, DEFAULT_READY_BAR, READY_BARS};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_synthesis::synth::note_details::{LanePlace, PickStroke};
use llamatron_synthesis::synth::oscillators::guitar::fingering::{FrettingHand, OpenTuning};
use llamatron_synthesis::synth::oscillators::guitar::{TechniqueSlots, PALM_MUTE};

use crate::generators::accompaniment::guitar::{Guitar, GuitarPlace};
use crate::generators::accompaniment::testing::{
    c_in, clip_written, Written, C_TRIAD, F_TRIAD, MIDDLE_OCTAVE, SIXTEENTHS, WRITTEN_LOUDNESS,
};
use crate::generators::parts::{parts_of, ClipEvent};
use crate::generators::GeneratorContext;
use crate::units::PERCENT;

/// The tempo the clips are played at, in quarter notes a minute, and the seed of the guitar's place.
const TEMPO: i64 = 120;
const SEED: i128 = 1;
const SIXTEENTHS_IN_A_BEAT: i128 = 4;
/// The notes of a power chord, in half steps above a C.
const POWER: &[i64] = &[0, 7];

/// The strokes of the bars, as they are written in the tables.
const N: GuitarStroke = GuitarStroke::Nothing;
const D: GuitarStroke = GuitarStroke::Down;
const U: GuitarStroke = GuitarStroke::Up;
const S: GuitarStroke = GuitarStroke::Stab;
const M: GuitarStroke = GuitarStroke::MutedBass;
const B: GuitarStroke = GuitarStroke::Bass;
const FIRST: GuitarStroke = GuitarStroke::String1;
const SECOND: GuitarStroke = GuitarStroke::String2;

/// A note that is heard: its start and its length in sixteenths, its half steps above a C, and its loudness as a
/// percentage of the written note's.
type Heard = (i128, i128, i64, i64);

/// A guitar with some settings, on a track whose instrument a hand frets where one is given.
fn guitar_through(guitar: &GeneratorSettings, instrument: Option<FrettingHand>) -> Guitar {
    let place = GuitarPlace {
        context: GeneratorContext {
            bar: Rational::whole(1),
            beat: Rational::new(SIXTEENTHS_IN_A_BEAT, SIXTEENTHS),
            seed: Some(SEED),
        },
        tempo: TEMPO.into(),
        instrument,
    };
    Guitar::of(guitar, &place).expect("the settings can be played")
}

/// What a guitar plays of a clip.
fn played(guitar: &Guitar, written: &[Written]) -> Vec<ClipEvent> {
    let played = guitar.generate(&clip_written(written)).expect("the guitar plays");
    parts_of(&played.sounds).into_iter().filter(ClipEvent::is_note).collect()
}

/// The notes a guitar plays of a clip, in the order they start, the lowest first.
fn heard(guitar: &Guitar, written: &[Written]) -> Vec<Heard> {
    let c = c_in(MIDDLE_OCTAVE).midi;
    let count = |time: Rational| (time * Rational::whole(SIXTEENTHS)).round();
    let percentage = |velocity: i64| {
        let share = Rational::new(i128::from(velocity) * PERCENT, i128::from(WRITTEN_LOUDNESS));
        share.round() as i64
    };
    let mut heard: Vec<Heard> = Vec::new();
    for part in played(guitar, written) {
        heard.extend(part.notes().iter().map(|note| {
            let length = note.length.expect("each note has its own length");
            (count(part.start), count(length), note.midi - c, percentage(note.velocity))
        }));
    }
    heard.sort();
    heard
}

/// A guitar whose bar is some strokes in eighth notes, those at some places accented, its strings struck together.
fn guitar_of(bar: &[GuitarStroke], accented: &[usize]) -> GeneratorSettings {
    let mut guitar = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    let strokes = bar.iter().map(|stroke| Data::text(stroke.word())).collect();
    let accents = (0..bar.len()).map(|place| Data::Bool(accented.contains(&place))).collect();
    guitar.set(&BAR, Some(Data::List(strokes))).expect("a bar");
    guitar.set(&ACCENTS, Some(Data::List(accents))).expect("its accents");
    guitar.set(&SPREAD, Some(0)).expect("no spread");
    guitar.set(&FADE, Some(0)).expect("no fade");
    guitar.set(&STROKES_SWITCH, Some(true)).expect("its strokes on");
    guitar
}

/// The settings of a guitar beside its bar.
type OwnSettings = fn(&mut GeneratorSettings);

/// A guitar with nothing set beside its bar.
const NOTHING_ELSE: OwnSettings = |_| {};
/// A guitar that makes an octave of each single note.
const OCTAVES: OwnSettings = |guitar| {
    guitar.set(&CHORDS_SWITCH, Some(true)).expect("shaped chords");
    guitar.set(&SINGLE_NOTES, Some(SingleNotes::Octave)).expect("an octave");
};
/// A guitar that slides into each chord from the fret below it.
const FROM_BELOW: OwnSettings = |guitar| {
    guitar.set(&APPROACH, Some(Approach::FromBelow)).expect("an approach");
};

/// A bar of strokes and its accented places, what a clip writes under it, and the notes that are heard.
struct StrokesRow {
    name: &'static str,
    bar: &'static [GuitarStroke],
    accented: &'static [usize],
    own: OwnSettings,
    written: &'static [Written],
    heard: &'static [Heard],
}

fn assert_heard(rows: &[StrokesRow]) {
    for row in rows {
        let mut guitar = guitar_of(row.bar, row.accented);
        (row.own)(&mut guitar);
        assert_eq!(heard(&guitar_through(&guitar, None), row.written), row.heard, "{}", row.name);
    }
}

const SINGLE_NOTES_UNDER_A_BAR: [StrokesRow; 4] = [
    StrokesRow {
        name: "a tune in sixteenths under a bar that strikes twice, accented",
        bar: &[N, N, S, N, N, N, S, N],
        accented: &[2, 6],
        own: NOTHING_ELSE,
        written: &[
            Written::Note(0, 1),
            Written::Note(2, 1),
            Written::Note(4, 1),
            Written::Rest(1),
            Written::Note(0, 1),
            Written::Note(2, 1),
            Written::Note(-3, 1),
            Written::Rest(1),
            Written::Note(0, 1),
            Written::Note(-7, 1),
            Written::Note(-3, 1),
            Written::Rest(1),
            Written::Note(0, 1),
            Written::Note(-5, 1),
            Written::Rest(2),
        ],
        heard: &[
            (0, 1, 0, 80),
            (1, 1, 2, 80),
            (2, 1, 4, 80),
            (4, 1, 0, 100),
            (5, 1, 2, 100),
            (6, 1, -3, 80),
            (8, 1, 0, 80),
            (9, 1, -7, 80),
            (10, 1, -3, 80),
            (12, 1, 0, 100),
            (13, 1, -5, 100),
        ],
    },
    StrokesRow {
        name: "before the bar's stroke, on it, after it, and longer than two cells",
        bar: &[N, D, N, N, N, N, N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[
            Written::Note(0, 2),
            Written::Note(2, 1),
            Written::Note(4, 1),
            Written::Note(5, 8),
            Written::Rest(4),
        ],
        heard: &[(0, 2, 0, 100), (2, 1, 2, 100), (3, 1, 4, 100), (4, 8, 5, 100)],
    },
    StrokesRow {
        name: "a long note under a bar that strikes in every cell",
        bar: &[D, U],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Note(0, 12), Written::Rest(4)],
        heard: &[(0, 12, 0, 100)],
    },
    StrokesRow {
        name: "a bar with nothing in it",
        bar: &[N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Note(0, 2), Written::Note(4, 2)],
        heard: &[(0, 2, 0, 100), (2, 2, 4, 100)],
    },
];

#[test]
fn a_single_note_is_heard_once_at_its_own_time_and_for_its_own_length_under_any_bar() {
    assert_heard(&SINGLE_NOTES_UNDER_A_BAR);
}

const CHORDS_UNDER_A_BAR: [StrokesRow; 12] = [
    StrokesRow {
        name: "a picked bar: begun again on a new chord, until the next bar line",
        bar: &[B, SECOND, FIRST, N, N, N, SECOND, FIRST],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[
            Written::Chord(C_TRIAD, 8),
            Written::Chord(F_TRIAD, 4),
            Written::Chord(F_TRIAD, 8),
        ],
        heard: &[
            (0, 2, 0, 100),
            (2, 2, 4, 100),
            (4, 4, 7, 100),
            (8, 2, 5, 100),
            (10, 2, 9, 100),
            (12, 4, 12, 100),
            (16, 2, 5, 100),
            (18, 2, 9, 100),
        ],
    },
    StrokesRow {
        name: "a picked bar under a new chord between two beats: begun again on the chord itself",
        bar: &[B, SECOND, FIRST, N, N, N, N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Chord(C_TRIAD, 6), Written::Chord(F_TRIAD, 10)],
        heard: &[
            (0, 2, 0, 100),
            (2, 2, 4, 100),
            (4, 2, 7, 100),
            (6, 2, 5, 100),
            (8, 2, 9, 100),
            (10, 6, 12, 100),
        ],
    },
    StrokesRow {
        name: "a muted bass on a new chord: the whole chord, then the root alone until it changes",
        bar: &[M, M],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[
            Written::Chord(C_TRIAD, 4),
            Written::Note(12, 2),
            Written::Chord(C_TRIAD, 2),
            Written::Chord(F_TRIAD, 4),
        ],
        heard: &[
            (0, 2, 0, 100),
            (0, 2, 4, 100),
            (0, 2, 7, 100),
            (2, 1, 0, 80),
            (4, 2, 12, 80),
            (6, 1, 0, 80),
            (8, 2, 5, 100),
            (8, 2, 9, 100),
            (8, 2, 12, 100),
            (10, 1, 5, 80),
        ],
    },
    StrokesRow {
        name: "struck later while it sounds: at that stroke",
        bar: &[N, D, N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Chord(C_TRIAD, 8)],
        heard: &[(2, 6, 0, 100), (2, 6, 4, 100), (2, 6, 7, 100)],
    },
    StrokesRow {
        name: "before a stab: one stab at its start",
        bar: &[N, N, S, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Chord(C_TRIAD, 2), Written::Rest(6)],
        heard: &[(0, 1, 0, 100), (0, 1, 4, 100), (0, 1, 7, 100)],
    },
    StrokesRow {
        name: "between a stroke down and one up: one stroke up at its start",
        bar: &[D, N, U, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Rest(2), Written::Chord(C_TRIAD, 2), Written::Rest(4)],
        heard: &[(2, 2, 0, 90), (2, 2, 4, 90), (2, 2, 7, 90)],
    },
    StrokesRow {
        name: "after the bar's last stroke: the stroke that the bar starts again with",
        bar: &[U, N, N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Rest(5), Written::Chord(C_TRIAD, 2), Written::Rest(1)],
        heard: &[(5, 2, 0, 90), (5, 2, 4, 90), (5, 2, 7, 90)],
    },
    StrokesRow {
        name: "a bar with nothing in it: one stroke down",
        bar: &[N, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Chord(C_TRIAD, 4)],
        heard: &[(0, 4, 0, 100), (0, 4, 4, 100), (0, 4, 7, 100)],
    },
    StrokesRow {
        name: "a riff of power chords in eighths under a bar that strikes quarters",
        bar: &[D, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[
            Written::Chord(POWER, 2),
            Written::Chord(POWER, 2),
            Written::Chord(POWER, 2),
            Written::Chord(POWER, 2),
        ],
        heard: &[
            (0, 2, 0, 100),
            (0, 2, 7, 100),
            (2, 2, 0, 100),
            (2, 2, 7, 100),
            (4, 2, 0, 100),
            (4, 2, 7, 100),
            (6, 2, 0, 100),
            (6, 2, 7, 100),
        ],
    },
    StrokesRow {
        name: "a sixth: the fifth raised to it",
        bar: &[GuitarStroke::Sixth, N],
        accented: &[],
        own: NOTHING_ELSE,
        written: &[Written::Chord(C_TRIAD, 4)],
        heard: &[(0, 4, 0, 100), (0, 4, 4, 100), (0, 4, 9, 100)],
    },
    StrokesRow {
        name: "a single note made an octave: struck as a chord",
        bar: &[N, D],
        accented: &[],
        own: OCTAVES,
        written: &[Written::Note(0, 4), Written::Note(2, 2)],
        heard: &[
            (2, 2, 0, 100),
            (2, 2, HALF_STEPS_PER_OCTAVE, 100),
            (4, 2, 2, 100),
            (4, 2, 2 + HALF_STEPS_PER_OCTAVE, 100),
        ],
    },
    StrokesRow {
        name: "a stab approached from the fret below: the chord itself after it",
        bar: &[S, N],
        accented: &[],
        own: FROM_BELOW,
        written: &[Written::Chord(C_TRIAD, 4), Written::Chord(F_TRIAD, 4)],
        heard: &[
            (0, 1, 0, 100),
            (0, 1, 4, 100),
            (0, 1, 7, 100),
            (4, 1, 4, 100),
            (4, 1, 8, 100),
            (4, 1, 11, 100),
            (5, 1, 5, 100),
            (5, 1, 9, 100),
            (5, 1, 12, 100),
        ],
    },
];

#[test]
fn a_chord_is_struck_by_the_bar_while_it_sounds_and_once_at_its_own_start_where_the_bar_does_not() {
    assert_heard(&CHORDS_UNDER_A_BAR);
}

/// A guitar whose strings ring.
const RINGING: OwnSettings = |guitar| {
    guitar.set(&LET_RING, Some(true)).expect("the strings ring");
};

/// The chord is on the A, D and G strings, at frets 3, 2 and 0. The first single note is at fret 2 of the G string, and
/// the other two are on the B string.
const TUNE_OVER_A_RINGING_CHORD: [StrokesRow; 1] = [StrokesRow {
    name: "a tune over a chord that rings, struck twice a bar",
    bar: &[D, N],
    accented: &[],
    own: RINGING,
    written: &[
        Written::ChordPast(C_TRIAD, 16, 4),
        Written::Note(9, 4),
        Written::Note(12, 4),
        Written::Note(14, 4),
    ],
    heard: &[
        (0, 4, 0, 100),
        (0, 4, 4, 100),
        (0, 8, 7, 100),
        (4, 4, 0, 100),
        (4, 4, 4, 100),
        (4, 4, 9, 100),
        (8, 4, 0, 100),
        (8, 4, 4, 100),
        (8, 4, 7, 100),
        (8, 4, 12, 100),
        (12, 4, 0, 100),
        (12, 4, 4, 100),
        (12, 4, 7, 100),
        (12, 4, 14, 100),
    ],
}];

#[test]
fn a_chord_that_still_sounds_is_not_struck_on_the_string_that_a_single_note_is_on() {
    assert_heard(&TUNE_OVER_A_RINGING_CHORD);
}

/// The way the pick moves for a single note in a cell of a stroke, whether it is palm-muted, and its loudness as a
/// percentage of the written note's.
type SingleNoteStroke = (GuitarStroke, PickStroke, bool, i64);

const SINGLE_NOTE_STROKES: [SingleNoteStroke; 16] = [
    (GuitarStroke::Nothing, PickStroke::Unset, false, 100),
    (GuitarStroke::Down, PickStroke::Down, false, 100),
    (GuitarStroke::Up, PickStroke::Up, false, 90),
    (GuitarStroke::Mute, PickStroke::Down, true, 50),
    (GuitarStroke::Stab, PickStroke::Down, false, 100),
    (GuitarStroke::Bass, PickStroke::Unset, false, 100),
    (GuitarStroke::MutedBass, PickStroke::Down, true, 80),
    (GuitarStroke::AltBass, PickStroke::Unset, false, 100),
    (GuitarStroke::Squeal, PickStroke::Down, false, 100),
    (GuitarStroke::String1, PickStroke::Unset, false, 100),
    (GuitarStroke::String2, PickStroke::Unset, false, 100),
    (GuitarStroke::String3, PickStroke::Unset, false, 100),
    (GuitarStroke::String4, PickStroke::Unset, false, 100),
    (GuitarStroke::String5, PickStroke::Unset, false, 100),
    (GuitarStroke::String6, PickStroke::Unset, false, 100),
    (GuitarStroke::Sixth, PickStroke::Down, false, 100),
];

#[test]
fn a_single_note_is_struck_as_the_cell_that_it_starts_in_says() {
    let listed: Vec<GuitarStroke> =
        SINGLE_NOTE_STROKES.iter().map(|(stroke, ..)| *stroke).collect();
    assert_eq!(listed, GuitarStroke::ALL, "every stroke has its row");
    let (above, lasts) = (4, 6);
    for (stroke, pick, is_muted, loudness) in SINGLE_NOTE_STROKES {
        let guitar = guitar_through(&guitar_of(&[stroke], &[]), None);
        let written = [Written::Note(above, lasts)];
        assert_eq!(heard(&guitar, &written), [(0, lasts, above, loudness)], "{stroke:?}");
        let style = played(&guitar, &written)[0].notes()[0].marks.style;
        assert_eq!(style.stroke, pick, "{stroke:?}");
        assert_eq!(style.techniques.has(PALM_MUTE), is_muted, "{stroke:?}");
    }
}

/// Two single notes, one in each cell of a bar of two.
const A_NOTE_IN_EACH_CELL: [Written; 2] = [Written::Note(0, 2), Written::Note(2, 2)];

#[test]
fn a_single_note_is_accented_by_its_cell_in_a_bar_with_accents() {
    let notes = played(&guitar_through(&guitar_of(&[D, D], &[0]), None), &A_NOTE_IN_EACH_CELL);
    let accents: Vec<bool> = notes.iter().map(|part| part.notes()[0].marks.accent).collect();
    assert_eq!(accents, [true, false]);
}

/// A guitar that plays a ready-made style: its bar and the settings that go with it.
fn guitar_in_style(style: &ReadyBar) -> GeneratorSettings {
    let mut guitar = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    let strokes = style.strokes.iter().map(|stroke| Data::text(stroke)).collect();
    let accents = style.accents.iter().map(|accent| Data::Bool(*accent)).collect();
    guitar.set(&BAR, Some(Data::List(strokes))).expect("its bar");
    guitar.set(&ACCENTS, Some(Data::List(accents))).expect("its accents");
    guitar.set(&CELL, Some(style.cell)).expect("its cell");
    let setup = style.setup.unwrap_or(GuitarSetup::DEFAULTS);
    guitar.set(&TUNING, setup.tuning).expect("its tuning");
    guitar.set(&POSITION, setup.position).expect("its position");
    guitar.set(&STRINGS, setup.strings).expect("its strings");
    guitar.set(&SINGLE_NOTES, setup.single_notes).expect("its single notes");
    guitar.set(&LET_RING, setup.let_ring).expect("its ringing");
    guitar.set(&SPREAD, setup.spread).expect("its spread");
    guitar.set(&FADE, setup.fade).expect("its fade");
    guitar.set(&CHORDS_SWITCH, Some(setup.has_chords_on)).expect("its chords on or off");
    guitar.set(&STROKES_SWITCH, Some(setup.has_strokes_on)).expect("its strokes on or off");
    guitar
}

/// The fret that the Guitar's own hand is at in the tests of a style that it plays.
const FIFTH_FRET: i64 = 5;
/// The strings of a guitar, lowest first.
const LOW_E: usize = 0;
const A_STRING: usize = 1;
const D_STRING: usize = 2;
const G_STRING: usize = 3;
const B_STRING: usize = 4;
const HIGH_E: usize = 5;
/// The E that the open high string plays, in half steps above the C of the clips.
const HIGH_E_ABOVE: i64 = 16;
/// A bar of the chord of C, then a bar of that E alone; and the chord alone.
const A_CHORD_THEN_A_TUNE: [Written; 2] =
    [Written::Chord(C_TRIAD, 8), Written::Note(HIGH_E_ABOVE, 8)];
const A_CHORD: [Written; 1] = [Written::Chord(C_TRIAD, 2)];

/// The hand of a Guitar in standard tuning, at the fifth fret.
fn hand_at_the_fifth_fret() -> FrettingHand {
    FrettingHand {
        tuning: OpenTuning::Standard,
        capo: 0,
        position: FIFTH_FRET,
        techniques: TechniqueSlots::ELECTRIC,
        taps_all: false,
    }
}

/// The strings and frets of each stroke or note that a style plays of a chord and a single note through a Guitar's hand.
fn places_through_a_hand(style: &GeneratorSettings, written: &[Written]) -> Vec<Vec<LanePlace>> {
    let guitar = guitar_through(style, Some(hand_at_the_fifth_fret()));
    let played = guitar.generate(&clip_written(written)).expect("the guitar plays");
    let places = |part: ClipEvent| -> Vec<LanePlace> {
        part.notes().iter().filter_map(|note| note.marks.style.place).collect()
    };
    parts_of(&played.sounds).into_iter().filter(ClipEvent::is_note).map(places).collect()
}

/// A style's chords are at its own Position, the open strings, and a tune between them is at the Guitar's.
#[test]
fn a_style_shapes_its_chords_at_its_own_position_and_a_tune_is_at_the_guitars() {
    let folk_strum = guitar_in_style(&DEFAULT_READY_BAR);
    let played = places_through_a_hand(&folk_strum, &A_CHORD_THEN_A_TUNE).concat();
    let c_at_the_nut = [(A_STRING, 3), (D_STRING, 2), (G_STRING, 0), (B_STRING, 1), (HIGH_E, 0)];
    for (string, fret) in c_at_the_nut {
        assert!(played.contains(&LanePlace::new(string, fret)), "string {string}, fret {fret}");
    }
    assert_eq!(played.last(), Some(&LanePlace::new(B_STRING, FIFTH_FRET)));
}

/// A chord that a strumming style leaves as it is written is struck at the Guitar's Position.
#[test]
fn a_chord_that_a_style_does_not_shape_is_at_the_guitars_position() {
    let as_written = guitar_of(&[D], &[]);
    let played = places_through_a_hand(&as_written, &A_CHORD);
    let at_the_fifth_fret = [(LOW_E, 8), (A_STRING, 7), (D_STRING, 5)];
    let expected: Vec<LanePlace> =
        at_the_fifth_fret.iter().map(|(string, fret)| LanePlace::new(*string, *fret)).collect();
    assert_eq!(played.concat(), expected);
}

/// Two bars of chords and single notes, on and off the beats, short and long.
const CHORDS_AND_A_TUNE: [Written; 14] = [
    Written::Chord(C_TRIAD, 4),
    Written::Note(12, 1),
    Written::Note(14, 1),
    Written::Note(16, 2),
    Written::Chord(F_TRIAD, 1),
    Written::Chord(C_TRIAD, 2),
    Written::Note(7, 1),
    Written::Note(9, 4),
    Written::Rest(1),
    Written::Chord(F_TRIAD, 2),
    Written::Note(5, 6),
    Written::Chord(C_TRIAD, 1),
    Written::Note(4, 1),
    Written::Chord(C_TRIAD, 5),
];

#[test]
fn every_ready_made_style_plays_each_written_chord_and_each_single_note() {
    for style in READY_BARS {
        let guitar = guitar_through(&guitar_in_style(style), None);
        let starts: Vec<Rational> =
            played(&guitar, &CHORDS_AND_A_TUNE).iter().map(|part| part.start).collect();
        let mut start = Rational::ZERO;
        for (index, written) in CHORDS_AND_A_TUNE.iter().enumerate() {
            let end = start + written.to_playable().place();
            let is_heard = starts.iter().any(|played| start <= *played && *played < end);
            let is_rest = matches!(written, Written::Rest(_));
            assert!(is_heard || is_rest, "{}: sound {index} of the clip", style.shown);
            start = end;
        }
    }
}
