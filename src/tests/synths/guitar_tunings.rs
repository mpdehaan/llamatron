// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunings of the Guitar's open strings: each open string sounds the note its tuning gives it, on its own string,
//! and the suggested range starts at the lowest and ends at the highest string's last fret.

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_TUNING, DADGAD, DROP_C, DROP_C_SHARP, DROP_D, ELECTRIC, FIVE_STRING, FOUR_STRING,
    FOUR_STRING_DROP_D, FOUR_STRING_HALF_STEP_DOWN, HALF_STEP_DOWN, NAME, OPEN_D, OPEN_E, OPEN_G,
    STANDARD, TUNING, WHOLE_STEP_DOWN,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::HIGHEST_FRET;
use llamatron_synthesis::synth::oscillators::{frequency_of, REGISTRY};

use crate::synths::guitar_lines::{between, line_note, played_line, SIXTEENTH};
use crate::synths::testing::{cents, instrument, pitch_near, placed_marks, sound, text};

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
