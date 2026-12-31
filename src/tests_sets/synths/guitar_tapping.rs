// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tapped Guitar as a person plays it: a tap on a silent string is in tune.

use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{PLAYED_WITH, POSITION, TAPPING};
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_tests_sets::instruments::to_played;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{cents, partial_near, text, whole, NoteAtSample, RATE};

use super::guitar_lines::between;
use super::guitar_presets::{played, preset_without_pick_noise_with, PICKED};

/// The strings that are tapped, by their places, the lowest first.
const LOW_E: usize = 0;
const G_STRING: usize = 3;
const B_STRING: usize = 4;
const HIGH_E: usize = 5;
/// The hand's place on the neck.
const FIFTH_FRET: i128 = 5;
/// Velocity 100, of 127, and the hardest, as shares of the greatest.
const TOUCH: f64 = 100.0 / MAX_VELOCITY;
const HARDEST: f64 = 1.0;
/// When a note's pitch is read, in seconds from its start to the middle of a window, and how long the window is.
const SETTLED: f64 = 0.050;
const WINDOW: f64 = 0.050;
/// How long a note sounds, in seconds.
const NOTE_SECONDS: f64 = 0.4;
/// One tap on a silent string, at a string's fret, and the most cents it is from its pitch.
const TAPS_IN_TUNE: [(usize, i64, f64); 12] = [
    (HIGH_E, 1, 4.0),
    (HIGH_E, 12, 4.0),
    (HIGH_E, 22, 4.0),
    (B_STRING, 1, 4.0),
    (B_STRING, 12, 4.0),
    (B_STRING, 22, 4.0),
    (G_STRING, 1, 6.0),
    (G_STRING, 12, 8.0),
    (G_STRING, 22, 12.0),
    (LOW_E, 1, 15.0),
    (LOW_E, 12, 22.0),
    (LOW_E, 22, 45.0),
];
/// The most times as many cents above its pitch the hardest tap is as a plain one.
const TIMES_AS_SHARP: f64 = 2.1;

/// The first Electric sound tapped, its hand at the fifth fret, with no Pick noise.
fn tapped() -> PlayedInstrument {
    let own = [(POSITION, whole(FIFTH_FRET)), (PLAYED_WITH, text(TAPPING))];
    to_played(&preset_without_pick_noise_with(PICKED, &own))
}

/// How far the first partial of a tap at a fret of a string at rest is above its pitch, in cents.
fn cents_of_tap(guitar: &PlayedInstrument, (string, fret): (usize, i64), velocity: f64) -> f64 {
    let pitch = (OpenTuning::Standard.open_strings()[string] + fret) as f64;
    let place = Some(LanePlace::new(string, fret));
    let style = NoteStyle { place, ..NoteStyle::NONE };
    let marks = NoteMarks { style, ..NoteMarks::default() };
    let end = (NOTE_SECONDS * RATE).round() as usize;
    let playing = played(guitar, &[NoteAtSample { pitch, marks, start: 0, end, velocity }], end);
    let window = between(&playing, SETTLED - WINDOW / 2.0, SETTLED + WINDOW / 2.0);
    let hertz = frequency_of(pitch);
    cents(partial_near(window, hertz), hertz)
}

#[test]
fn a_tap_on_a_silent_string_is_in_tune() {
    let guitar = tapped();
    for (string, fret, most) in TAPS_IN_TUNE {
        let [plain, hardest] =
            [TOUCH, HARDEST].map(|velocity| cents_of_tap(&guitar, (string, fret), velocity));
        let tap = format!("string {string}, fret {fret}: {plain:.1} cents, hardest {hardest:.1}");
        assert!(plain.abs() <= most, "{tap}");
        assert!(hardest / plain.max(1.0) <= TIMES_AS_SHARP, "{tap}");
    }
}
