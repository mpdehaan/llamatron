// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll beside what is heard: each note drawn over the steps it sounds for, on the rows of the notes that its
//! step plays, and named as it plays, as the pattern's Listen sends them on a clock moved on by hand.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::data::Data;
use llamatron_drawing::drawn::{Dot, DotArea, Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use llamatron_drawing::pattern_grid::CELL_DOTS;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{
    Accidental, BassNote, ChordSymbol, GateModifier, PatternRowWords,
};
use llamatron_model::objects::pattern::notes::scale_run;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::step_description::step_description;
use llamatron_model::values::note::semitones_above_c;
use llamatron_session::input::key::Key;

use crate::testing::box_areas;
use crate::testing::constants::BORROWED_SCALES;
use crate::window::input::{UiGlassRoom, UiGridCell, UiUserInput};
use crate::window::pattern_edits_tests::press;
use crate::window::roll_keys_tests::{listened_notes, on_roll_of, roll_name, UiStepValue};
use crate::window::UiWindow;

const LONGER_KEY: Key = Key::Character(']');
const SHORTER_KEY: Key = Key::Character('[');
/// The step the tests' note stands on, and the steps after it.
const NOTE_STEP: usize = 0;
const STEP_AFTER: usize = 1;
const STEP_AFTER_A_REST: usize = 2;
const OCTAVE_HALF_STEPS: i64 = 12;

/// The notes seen or heard: the MIDI notes that start on a step and cover so many steps, by the step and how many.
pub(in crate::window) type UiCoveringNotes = BTreeMap<(usize, usize), BTreeSet<i64>>;

/// A note's Gate, of four of the pattern's steps of 1/16, its Dot and the step tied to it, the key pressed on it, and
/// how many steps it then sounds for.
struct UiLengthCase {
    gate: Option<Rational>,
    dot: Option<&'static str>,
    tie: Option<usize>,
    key: Option<Key>,
    steps: usize,
}

/// A Gate of four of the pattern's steps of 1/16.
const QUARTER: Rational = Rational::from_lowest_terms(1, 4);
const FOUR_STEPS: Option<Rational> = Some(QUARTER);
const DOTTED: Option<&str> = Some(GateModifier::DOTTED);
const LONGER: Option<Key> = Some(LONGER_KEY);
const SHORTER: Option<Key> = Some(SHORTER_KEY);
const NEXT: Option<usize> = Some(STEP_AFTER);
const PAST_A_REST: Option<usize> = Some(STEP_AFTER_A_REST);

static LENGTH_CASES: [UiLengthCase; 9] = [
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: None, key: None, steps: 4 },
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: None, key: LONGER, steps: 5 },
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: None, key: SHORTER, steps: 3 },
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: NEXT, key: None, steps: 2 },
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: NEXT, key: LONGER, steps: 3 },
    UiLengthCase { gate: FOUR_STEPS, dot: None, tie: NEXT, key: SHORTER, steps: 1 },
    UiLengthCase { gate: None, dot: None, tie: PAST_A_REST, key: None, steps: 1 },
    UiLengthCase { gate: None, dot: DOTTED, tie: None, key: None, steps: 2 },
    UiLengthCase { gate: FOUR_STEPS, dot: DOTTED, tie: None, key: LONGER, steps: 7 },
];

impl UiLengthCase {
    /// What its step and the steps after it hold beside the note.
    fn values(&self) -> Vec<UiStepValue> {
        let gate = self.gate.map(|gate| (NOTE_STEP, PatternRowWords::GATE, Data::fraction(gate)));
        let dot = self.dot.map(|dot| (NOTE_STEP, PatternRowWords::DOT, Data::text(dot)));
        let tie = self.tie.map(|step| (step, PatternRowWords::TIE, Data::Bool(true)));
        [gate, dot, tie].into_iter().flatten().collect()
    }
}

/// The degrees the tests' step plays of the scales it borrows.
const DEGREES: [i64; 2] = [3, 6];
/// What the step that borrows a scale holds beside its note: nothing, a chord, a chord over a Bass and over a sharp
/// Bass, and a sharp chord over a Bass.
static VOICINGS: [&[(&str, &str)]; 5] = [
    &[],
    &[(PatternRowWords::CHORD, ChordSymbol::SCALE_TRIAD)],
    &[(PatternRowWords::CHORD, ChordSymbol::SCALE_TRIAD), (PatternRowWords::BASS, BassNote::FIFTH)],
    &[
        (PatternRowWords::CHORD, ChordSymbol::SCALE_TRIAD),
        (PatternRowWords::BASS, BassNote::SHARP_THIRD),
    ],
    &[
        (PatternRowWords::CHORD, ChordSymbol::SCALE_TRIAD),
        (PatternRowWords::BASS, BassNote::FIFTH),
        (PatternRowWords::ACCIDENTAL, Accidental::SHARP),
    ],
];

/// A glass tall enough for three octaves of the Roll's rows.
pub(in crate::window) const TALL_ROOM: UiGlassRoom = UiGlassRoom { lines: 56, columns: 120 };

/// The window on the Roll of a pattern of one note, a degree on the first step, with values written on its steps, every
/// row of its notes on screen.
fn on_note(degree: i64, values: &[UiStepValue]) -> UiWindow {
    let note = (NOTE_STEP, PatternRowWords::DEGREE, Data::whole(degree));
    let mut window = on_roll_of(&[&[note], values].concat());
    window.perform(UiUserInput::Room(TALL_ROOM));
    window
}

/// The areas of the notes a drawing draws in a role, the bars of tied steps, which arcs join, as one note's.
fn note_areas(drawing: &Drawing, role: Role) -> Vec<DotArea> {
    let mut areas: Vec<DotArea> = Vec::new();
    let mut bars = box_areas(drawing, role);
    bars.sort_by_key(|bar| (bar.top, bar.left));
    for bar in bars {
        match areas.last_mut() {
            Some(note) if is_tied(drawing, note, &bar) => {
                note.width = bar.left + bar.width - note.left;
            }
            _ => areas.push(bar),
        }
    }
    areas
}

/// Whether a drawing draws a tie's arc from under a note to under the bar after it.
fn is_tied(drawing: &Drawing, note: &DotArea, bar: &DotArea) -> bool {
    let is_under = |area: &DotArea, dot: &Dot| {
        dot.y == area.top + area.height && (area.left..=area.left + area.width).contains(&dot.x)
    };
    drawing.primitives.iter().any(|shape| match shape {
        Primitive::Curve { from, to, role: Role::Tie, .. } => {
            is_under(note, from) && is_under(bar, to)
        }
        _ => false,
    })
}

/// The notes drawn on the Roll as boxes, a chord's root left out where another note is drawn for it.
pub(in crate::window) fn drawn(window: &UiWindow) -> UiCoveringNotes {
    let grid = window.live_page().and_then(|page| page.grid).expect("the Roll's drawing");
    let shown = window.shown_pattern().expect("a pattern");
    let roll = Roll::of(window.session.document.scope(), &shown.name);
    let scale = roll.scale().expect("the pattern plays in one scale");
    let root = scale_run(roll.setlist, scale)[0].rem_euclid(OCTAVE_HALF_STEPS);
    let spots = window.roll_spots(&shown);
    let mut notes = UiCoveringNotes::new();
    for area in [Role::Note, Role::ChordNote].map(|role| note_areas(&grid.drawing, role)).concat() {
        let spot_at = |x: u32| {
            let (column, dot) = (x / DOTS_ACROSS, x % DOTS_ACROSS);
            let cell = UiGridCell { line: area.top / DOTS_DOWN, column, dot };
            spots(cell).expect("a cell under the note's box")
        };
        let (first, last) = (spot_at(area.left + CELL_DOTS / 2), spot_at(area.left + area.width));
        let steps = last.step + 1 - first.step;
        notes.entry((first.step, steps)).or_default().insert(first.pitch + root);
    }
    notes
}

/// The half steps above C of the note the sentence under the Roll names.
fn named(window: &UiWindow) -> Option<i64> {
    let name = roll_name(window);
    let document = &window.session.document;
    let roll = Roll::of(document.scope(), &name);
    let sentence = step_description(&roll, document.song(), NOTE_STEP);
    let note = sentence.split_whitespace().nth(NOTE_WORD)?;
    semitones_above_c(
        note.trim_end_matches(|letter: char| !letter.is_alphabetic() && letter != '#'),
    )
}

/// Which word of the sentence, such as `Step 1: E4 in C major`, names the note.
const NOTE_WORD: usize = 2;

/// The pattern's notes as its Listen sends them the first time through.
pub(in crate::window) fn heard(window: &mut UiWindow) -> UiCoveringNotes {
    let mut notes = UiCoveringNotes::new();
    for note in listened_notes(window) {
        let steps = (note.end - note.start).ceil() as usize;
        notes.entry((note.start.floor() as usize, steps)).or_default().insert(note.number);
    }
    notes
}

/// A note is drawn as long as it is heard: its ties set its length where it has a Gate too, a tie after a rest holds
/// nothing, and its Dot counts without a Gate; `]` and `[` make it a step longer and shorter as heard.
#[test]
fn a_note_of_the_roll_is_drawn_as_long_as_it_is_heard() {
    for case in &LENGTH_CASES {
        let values = case.values();
        let mut window = on_note(1, &values);
        press(&mut window, case.key.as_slice());
        let spans =
            |notes: &UiCoveringNotes| -> Vec<(usize, usize)> { notes.keys().copied().collect() };
        let what = format!("{values:?} and {:?}", case.key);
        assert_eq!(spans(&heard(&mut window)), [(NOTE_STEP, case.steps)], "{what}, heard");
        assert_eq!(spans(&drawn(&window)), [(NOTE_STEP, case.steps)], "{what}, drawn");
    }
}

/// A step that borrows a scale is drawn on the rows of the notes it plays, its note's or its chord's and its Bass's, and
/// the sentence under the Roll names the note it plays.
#[test]
fn a_step_that_borrows_a_scale_is_drawn_and_named_as_it_plays() {
    for kind in BORROWED_SCALES {
        for voicing in VOICINGS {
            for degree in DEGREES {
                let scale = (PatternRowWords::CHORD_SCALE, kind);
                let values: Vec<UiStepValue> = std::iter::once(&scale)
                    .chain(voicing)
                    .map(|(row, value)| (NOTE_STEP, *row, Data::text(value)))
                    .collect();
                let mut window = on_note(degree, &values);
                let heard = heard(&mut window);
                let what = format!("{voicing:?} on {degree} of {kind}");
                assert_eq!(drawn(&window), heard, "{what}");
                let named = named(&window).expect("the sentence names a note");
                let (_, pitches) = heard.first_key_value().expect("a note");
                let is_named = |pitch: &i64| pitch.rem_euclid(OCTAVE_HALF_STEPS) == named;
                assert!(pitches.iter().any(is_named), "{what} is named {named}");
            }
        }
    }
}

/// The step the later note of the overlapping ones starts on, inside the first.
const LATER_STEP: usize = 2;
/// A note of four steps with a note of one step starting inside it: the first step's Chord, the later note's degree
/// where the first's is 1, and the notes then drawn and heard, each as the step it starts on, its steps and how many
/// notes of the first step's chord or of the later step last so long.
type UiOverlapCase = (Option<&'static str>, i64, &'static [((usize, usize), usize)]);
const TRIAD: Option<&str> = Some(ChordSymbol::SCALE_TRIAD);
static OVERLAP_CASES: [UiOverlapCase; 4] = [
    (None, 2, &[((NOTE_STEP, 4), 1), ((LATER_STEP, 1), 1)]),
    (None, 1, &[((NOTE_STEP, 2), 1), ((LATER_STEP, 1), 1)]),
    (TRIAD, 2, &[((NOTE_STEP, 4), 3), ((LATER_STEP, 1), 1)]),
    (TRIAD, 1, &[((NOTE_STEP, 2), 1), ((NOTE_STEP, 4), 2), ((LATER_STEP, 1), 1)]),
];

/// A note goes on being drawn, as it is heard, under a later note of another pitch, and ends where its own pitch
/// starts again, each note of a chord on its own.
#[test]
fn notes_that_overlap_are_drawn_as_long_as_each_is_heard() {
    for (chord, later, expected) in OVERLAP_CASES {
        let chord = chord.map(|chord| (NOTE_STEP, PatternRowWords::CHORD, Data::text(chord)));
        let later_note = (LATER_STEP, PatternRowWords::DEGREE, Data::whole(later));
        let gate = (NOTE_STEP, PatternRowWords::GATE, Data::fraction(QUARTER));
        let values: Vec<UiStepValue> = chord.into_iter().chain([later_note, gate]).collect();
        let mut window = on_note(1, &values);
        let counts = |notes: &UiCoveringNotes| -> Vec<((usize, usize), usize)> {
            notes.iter().map(|(span, pitches)| (*span, pitches.len())).collect()
        };
        let heard = heard(&mut window);
        assert_eq!(counts(&heard), expected, "{values:?}, heard");
        assert_eq!(drawn(&window), heard, "{values:?}, drawn");
    }
}

/// How many of the pattern's steps of 1/16 a gliding note runs on into the next: a 128th note.
const GLIDE_RUN_ON: f64 = 0.125;

/// A note that glides runs on into the next as it is heard, so that a synth slides between the two, and is drawn to
/// where the next note starts, never over it.
#[test]
fn a_gliding_note_is_drawn_to_the_start_of_the_next() {
    let next = (STEP_AFTER, PatternRowWords::DEGREE, Data::whole(DEGREES[0]));
    let mut window = on_note(1, &[next, (NOTE_STEP, PatternRowWords::GLIDE, Data::Bool(true))]);
    let heard = listened_notes(&mut window);
    let run_on = heard[0].end - heard[1].start;
    assert!((run_on - GLIDE_RUN_ON).abs() < f64::EPSILON, "heard running on by {run_on}");
    let spans: Vec<(usize, usize)> = drawn(&window).into_keys().collect();
    assert_eq!(spans, [(NOTE_STEP, 1), (STEP_AFTER, 1)], "drawn side by side");
}
