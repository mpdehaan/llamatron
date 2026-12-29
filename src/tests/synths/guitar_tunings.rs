// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunings of the Guitar's open strings: each open string sounds the note its tuning gives it, on its own string, also
//! where a note tunes it from the Guitar's own tuning, and the suggested range starts at the lowest and ends at the
//! highest string's last fret.

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_TUNING, DADGAD, DROP_C, DROP_C_SHARP, DROP_D, ELECTRIC, FIVE_STRING, FOUR_STRING,
    FOUR_STRING_DROP_D, FOUR_STRING_HALF_STEP_DOWN, HALF_STEP_DOWN, NAME, OPEN_D, OPEN_E, OPEN_G,
    STANDARD, TUNING, WHOLE_STEP_DOWN,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::HIGHEST_FRET;
use llamatron_synthesis::synth::oscillators::{frequency_of, REGISTRY};

use crate::synths::guitar_lines::{
    between, decibels, line_note, played_line, PLAYED_VELOCITY, SIXTEENTH,
};
use crate::synths::testing::{
    cents, engine_of, instrument, pitch_near, placed_marks, power_at, rendered, schedule_notes,
    sound, text, NoteAtSample, RATE,
};

/// A mode of the Guitar, its Tuning's file key, a tuning, and the notes of its open strings by MIDI number, the lowest
/// string's first.
type TunedStrings = (&'static str, &'static str, &'static str, &'static [u8]);
/// The open strings of every tuning.
const TUNINGS: [TunedStrings; 14] = [
    (ELECTRIC, TUNING, STANDARD, &[40, 45, 50, 55, 59, 64]),
    (ELECTRIC, TUNING, DROP_D, &[38, 45, 50, 55, 59, 64]),
    (ELECTRIC, TUNING, OPEN_G, &[38, 43, 50, 55, 59, 62]),
    (ELECTRIC, TUNING, OPEN_D, &[38, 45, 50, 54, 57, 62]),
    (ELECTRIC, TUNING, DADGAD, &[38, 45, 50, 55, 57, 62]),
    (ELECTRIC, TUNING, HALF_STEP_DOWN, &[39, 44, 49, 54, 58, 63]),
    (ELECTRIC, TUNING, WHOLE_STEP_DOWN, &[38, 43, 48, 53, 57, 62]),
    (ELECTRIC, TUNING, DROP_C_SHARP, &[37, 44, 49, 54, 58, 63]),
    (ELECTRIC, TUNING, DROP_C, &[36, 43, 48, 53, 57, 62]),
    (ELECTRIC, TUNING, OPEN_E, &[40, 47, 52, 56, 59, 64]),
    (BASS, BASS_TUNING, FOUR_STRING, &[28, 33, 38, 43]),
    (BASS, BASS_TUNING, FOUR_STRING_DROP_D, &[26, 33, 38, 43]),
    (BASS, BASS_TUNING, FOUR_STRING_HALF_STEP_DOWN, &[27, 32, 37, 42]),
    (BASS, BASS_TUNING, FIVE_STRING, &[23, 28, 33, 38, 43]),
];
/// How long a note is down and how long it is played, in seconds, and when its pitch is read, once the pluck's stretch
/// has died down.
const DOWN_SECONDS: f64 = 1.2;
const PLAYED_SECONDS: f64 = 1.3;
const SETTLED_FROM: f64 = 0.8;
const SETTLED_TO: f64 = 1.1;
/// How near its note a string must sound, in cents.
const IN_TUNE_CENTS: f64 = 10.0;
/// The half steps from a low E string to one in drop D; when its first partial is read first, in seconds; and how near
/// two falls of it must be, in decibels.
const DROPPED: i64 = -2;
const EARLY: (f64, f64) = (0.1, 0.4);
const FALLS_ALIKE: f64 = 0.5;

/// The Guitar in a mode with a tuning.
fn tuned((mode, setting, tuning, _): TunedStrings) -> Instrument {
    let pairs = [(spec::TYPE, text(NAME)), (spec::MODE, text(mode)), (setting, text(tuning))];
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

#[test]
fn each_open_string_of_each_tuning_sounds_its_note() {
    let down = (DOWN_SECONDS / SIXTEENTH) as i128;
    for row in TUNINGS {
        let (_, _, tuning, open) = row;
        let played = tuned(row);
        for (string, pitch) in open.iter().enumerate() {
            let pitch = f64::from(*pitch);
            let marks = placed_marks(&played, pitch, NoteMarks::default());
            assert_eq!(marks.style.place, Some(LanePlace::new(string, 0)), "{tuning}, {pitch}");
            let playing = played_line(&played, &[line_note(pitch, 0, down)], PLAYED_SECONDS);
            let settled = between(&playing, SETTLED_FROM, SETTLED_TO);
            let heard = cents(pitch_near(settled, frequency_of(pitch)), frequency_of(pitch));
            assert!(heard.abs() < IN_TUNE_CENTS, "{tuning}, {pitch}: {heard} cents");
        }
    }
}

/// What a Guitar plays of open strings tuned for the notes they play, each by its string, its note and the half steps from
/// the Guitar's own tuning, all started together and down for as long as a test's notes are.
fn retuned_strings(played: &Instrument, strings: &[(usize, f64, i64)]) -> Vec<f32> {
    let end = (DOWN_SECONDS * RATE) as usize;
    let struck = |(string, pitch, half_steps): &(usize, f64, i64)| {
        let place = Some(LanePlace::new(*string, 0).retuned_by(*half_steps));
        let style = NoteStyle { place, ..NoteStyle::NONE };
        let marks = NoteMarks { style, ..NoteMarks::default() };
        NoteAtSample { pitch: *pitch, marks, start: 0, end, velocity: PLAYED_VELOCITY }
    };
    let mut engine = engine_of(played);
    schedule_notes(&mut engine, &strings.iter().map(struck).collect::<Vec<_>>());
    rendered(&mut engine, (PLAYED_SECONDS * RATE) as i64).0
}

/// A clip in another tuning of as many strings plays each open string of the Guitar at that tuning's note.
#[test]
fn an_open_string_tuned_for_a_note_sounds_that_tunings_note() {
    for row in TUNINGS {
        let (mode, setting, tuning, open) = row;
        let own =
            TUNINGS.iter().find(|(of, _, _, strings)| *of == mode && strings.len() == open.len());
        let own = *own.expect("the mode's first tuning of as many strings");
        for (string, (pitch, from)) in open.iter().zip(own.3).enumerate() {
            let half_steps = i64::from(*pitch) - i64::from(*from);
            let hertz = frequency_of(f64::from(*pitch));
            let playing = retuned_strings(&tuned(own), &[(string, f64::from(*pitch), half_steps)]);
            let settled = between(&playing, SETTLED_FROM, SETTLED_TO);
            let heard = cents(pitch_near(settled, hertz), hertz);
            assert!(heard.abs() < IN_TUNE_CENTS, "{setting} {tuning}, {pitch}: {heard} cents");
        }
    }
}

/// The lowest string tuned to D for a note loses its first partial as fast as that of a guitar in drop D.
#[test]
fn a_string_tuned_down_for_a_note_falls_as_one_of_a_guitar_in_that_tuning() {
    let [standard, drop_d, ..] = TUNINGS;
    let low_d = f64::from(drop_d.3[0]);
    let fall = |guitar: TunedStrings, half_steps: i64| {
        let playing = retuned_strings(&tuned(guitar), &[(0, low_d, half_steps)]);
        let power = |(from, to)| power_at(between(&playing, from, to), frequency_of(low_d));
        decibels(power(EARLY), power((SETTLED_FROM, SETTLED_TO)))
    };
    let (for_a_note, in_drop_d) = (fall(standard, DROPPED), fall(drop_d, 0));
    let apart = (for_a_note - in_drop_d).abs();
    assert!(apart < FALLS_ALIKE, "{for_a_note} dB tuned for the note, {in_drop_d} dB in drop D");
}

#[test]
fn the_suggested_range_runs_from_the_lowest_open_string_to_the_highest_strings_last_fret() {
    let entry = REGISTRY.iter().find(|entry| entry.name == NAME).expect("the Guitar");
    for row in TUNINGS {
        let (_, _, tuning, open) = row;
        let oscillators: Data = Sound::of(&tuned(row)).part(OSCILLATORS);
        let last_fret = open[open.len() - 1] + HIGHEST_FRET as u8;
        assert_eq!((entry.suggested_range)(&oscillators), Some(open[0]..=last_fret), "{tuning}");
    }
}
