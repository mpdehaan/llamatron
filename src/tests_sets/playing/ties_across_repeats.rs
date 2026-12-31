// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tie on a pattern's first step lengthens the last note of the clip's repeat before it, as a tie inside the pattern
//! lengthens the note before it: whatever the note's Gate, its keyswitch with it, and nothing after a rest.

use llamatron_core::data::Data;
use llamatron_engine::clip::FinishedClip;
use llamatron_engine::timing::{keyswitch_events, timed_events, NoteEvent};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{PatternRowWords, KEYSWITCH_SLOT_COUNT};
use llamatron_model::objects::instrument::named_keyswitch::NamedKeyswitch;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::scenarios::{first_clip, pattern_of, song_of_pattern, STEP_SIZE};
use llamatron_tests_sets::{test_names, track_id};

const STEPS: usize = 4;
const LAST_STEP: usize = STEPS - 1;
const REPEATS: i64 = 2;
const DEGREE: i64 = 1;
const GATE: Rational = Rational::from_lowest_terms(1, 8);
const KEYSWITCH: &str = "sustain";
const KEYSWITCH_NOTE: i64 = 24;
/// What is read of a clip: its first note and its first keyswitch.
const NOTE_AND_KEYSWITCH: usize = 2;

fn start_of(step: usize) -> Rational {
    Rational::new(STEP_SIZE.0, STEP_SIZE.1) * Rational::whole(step as i128)
}

fn instrument_with_keyswitch() -> Instrument {
    let mut instrument = Instrument::through_midi_device(test_names::LEAD);
    let mut slots = vec![NamedKeyswitch::default(); KEYSWITCH_SLOT_COUNT as usize];
    slots[0] = NamedKeyswitch::new(KEYSWITCH, KEYSWITCH_NOTE).expect("a keyswitch");
    instrument.set_keyswitch_map(slots).expect("the keyswitch map");
    instrument
}

/// The clip that plays, twice over, one note with a short Gate on a step and a tie on the pattern's first step.
fn clip_of_note_on(note_step: usize) -> FinishedClip {
    let mut degrees = [None; STEPS];
    degrees[note_step] = Some(DEGREE);
    let mut pattern = pattern_of(&degrees, &[]);
    let written = [
        (0, PatternRowWords::TIE, Data::Bool(true)),
        (note_step, PatternRowWords::GATE, Data::fraction(GATE)),
        (note_step, PatternRowWords::KEYSWITCH, Data::List(vec![Data::whole(0)])),
    ];
    for (step, row, value) in written {
        pattern.set_value(row, step, Some(value)).expect("a value the row takes");
    }
    let mut set = song_of_pattern(pattern, TrackType::Normal, instrument_with_keyswitch());
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(lead)).expect("the clip");
    clip.set_repeat(Some(REPEATS)).expect("a repeat");
    first_clip(&set, test_names::LEAD)
}

/// Where the clip's first note starts and ends, and where its keyswitch does.
fn first_spans(clip: &FinishedClip) -> [(Rational, Rational); NOTE_AND_KEYSWITCH] {
    let (notes, length) = timed_events(clip).expect("the clip's notes");
    let first = |notes: &[NoteEvent]| (notes[0].start, notes[0].end);
    [first(&notes), first(&keyswitch_events(clip, length))]
}

#[test]
fn a_tie_on_the_first_step_lengthens_the_last_steps_note_of_the_repeat_before_and_no_earlier_one() {
    let before_last = LAST_STEP - 1;
    let ends = [
        (LAST_STEP, start_of(STEPS + 1)),
        (before_last, start_of(before_last) + GATE),
    ];
    for (note_step, end) in ends {
        let spans = first_spans(&clip_of_note_on(note_step));
        assert_eq!(spans, [(start_of(note_step), end); NOTE_AND_KEYSWITCH], "step {note_step}");
    }
}
