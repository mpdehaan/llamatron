// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll beside what is heard: each note drawn over the steps it sounds for, on the rows of the notes that its
//! step plays, and named as it plays, as the pattern's Listen sends them on a clock moved on by hand.

use core::time::Duration;
use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{Accidental, GateModifier, PatternRowWords};
use llamatron_model::objects::pattern::notes::{note_steps, scale_run};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::step_description::step_description;
use llamatron_model::values::note::semitones_above_c;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;

use crate::testing::constants::BORROWED_SCALES;
use crate::window::pattern_edits_tests::press;
use crate::window::roll_keys_tests::{on_empty_roll, roll_name};
use crate::window::tests::choose;
use crate::window::UiWindow;

const LONGER_KEY: Key = Key::Character(']');
const SHORTER_KEY: Key = Key::Character('[');
/// The step the tests' note stands on, and the steps after it.
const NOTE_STEP: usize = 0;
const STEP_AFTER: usize = 1;
const STEP_AFTER_A_REST: usize = 2;
/// The clock's steps while a pattern is heard, enough for its first bar, and how far apart they are.
const CLOCK_STEPS: usize = 30;
const CLOCK_STEP: Duration = Duration::from_millis(100);
const OCTAVE_HALF_STEPS: i64 = 12;

/// What a test writes on a step beside its note: the step, the row and the value.
type UiStepValue = (usize, &'static str, Data);

/// A note seen or heard: the step it starts on, how many steps it covers, and its MIDI notes.
type UiCoveringNote = (usize, usize, BTreeSet<i64>);

/// A note's Gate, of four of the pattern's steps of 1/16, its Dot and the step tied to it, the key pressed on it, and
/// how many steps it then sounds for.
struct UiLengthCase {
    gate: Option<&'static str>,
    dot: Option<&'static str>,
    tie: Option<usize>,
    key: Option<Key>,
    steps: usize,
}

const FOUR_STEPS: Option<&str> = Some("1/4");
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
        let gate = self.gate.map(|gate| (NOTE_STEP, PatternRowWords::GATE, Data::text(gate)));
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
    &[(PatternRowWords::CHORD, "3")],
    &[(PatternRowWords::CHORD, "3"), (PatternRowWords::BASS, "5")],
    &[(PatternRowWords::CHORD, "3"), (PatternRowWords::BASS, "#3")],
    &[
        (PatternRowWords::CHORD, "3"),
        (PatternRowWords::BASS, "5"),
        (PatternRowWords::ACCIDENTAL, Accidental::SHARP),
    ],
];

/// The window on the Roll of a pattern of one note, a degree on the first step, with values written on its steps.
fn on_note(degree: i64, values: &[UiStepValue]) -> UiWindow {
    let mut window = on_empty_roll();
    let name = roll_name(&window);
    let note = (NOTE_STEP, PatternRowWords::DEGREE, Data::whole(degree));
    let written = window.session.document.change_pattern(&name, |pattern| {
        let mut values = std::iter::once(&note).chain(values);
        let written = values
            .try_for_each(|(step, row, value)| pattern.set_value(row, *step, Some(value.clone())));
        written.map_err(Refused::from)
    });
    written.expect("the pattern takes the values");
    let cursor = &mut window.session.navigation.trail_mut().top_mut().pattern;
    cursor.go_to_step(NOTE_STEP);
    cursor.go_to_pitch(None);
    window
}

/// The pattern's notes as the Roll draws them, a chord's root left out where another note is drawn for it.
fn drawn(window: &UiWindow) -> Vec<UiCoveringNote> {
    let name = roll_name(window);
    let roll = Roll::of(window.session.document.scope(), &name);
    let scale = roll.scale().expect("the pattern plays in one scale");
    let root = scale_run(roll.setlist, scale)[0].rem_euclid(OCTAVE_HALF_STEPS);
    let note = |step: usize| {
        let own = roll.pitch_of(step).filter(|_| !roll.is_root_moved_or_omitted(step));
        let pitches = roll.ghost_pitches(step).into_iter().chain(own);
        (step, roll.note_span(step), pitches.map(|pitch| pitch + root).collect())
    };
    note_steps(roll.pattern).into_iter().map(note).collect()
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
fn heard(window: &mut UiWindow) -> Vec<UiCoveringNote> {
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    window.perform(choose(Command::Listen));
    for _ in 0..CLOCK_STEPS {
        clock.advance(CLOCK_STEP);
        window.tick();
    }
    let sent = window.session.playback.preview().sent_events().to_vec();
    window.perform(choose(Command::Stop));
    let name = roll_name(window);
    let step_size = Roll::of(window.session.document.scope(), &name).step_size;
    let first = sent.first().expect("the pattern is heard").tag.clone();
    let mut notes: Vec<UiCoveringNote> = Vec::new();
    let is_kind = |kind: i64, wanted: u8| kind == i64::from(wanted);
    for start in sent.iter().filter(|event| event.tag == first && is_kind(event.kind, NOTE_ON)) {
        let end = sent.iter().find(|event| {
            is_kind(event.kind, NOTE_OFF)
                && event.number == start.number
                && event.whole > start.whole
        });
        let length = (end.expect("the note ends").whole - start.whole) / step_size;
        let step = (start.whole / step_size).floor() as usize;
        match notes.iter_mut().find(|(other, ..)| *other == step) {
            Some((_, _, pitches)) => _ = pitches.insert(start.number),
            None => {
                let steps = length.to_float().ceil() as usize;
                notes.push((step, steps, BTreeSet::from([start.number])));
            }
        }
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
        let spans = |notes: &[UiCoveringNote]| -> Vec<(usize, usize)> {
            notes.iter().map(|(step, span, _)| (*step, *span)).collect()
        };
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
                let (_, _, pitches) = heard.first().expect("a note");
                let is_named = |pitch: &i64| pitch.rem_euclid(OCTAVE_HALF_STEPS) == named;
                assert!(pitches.iter().any(is_named), "{what} is named {named}");
            }
        }
    }
}
