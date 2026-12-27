// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's strings, each sounding one note at a time, as a person plays them: two notes only one string reaches,
//! struck together, sound one of them; a note that ends falls silent soon after; a note on a string that still sounds
//! cuts the note before off; and a fretted string stays as bright as an open one while it rings.

use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::LanePlace;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;

use crate::synths::guitar_lines::{
    between, decibels, line_note, placed_line, played_line, played_line_with, LineTouch,
    LINE_TEMPO, SIXTEENTH,
};
use crate::synths::testing::{energy_of, energy_of_bin, instrument, power_at, sound, text};

/// F1, F#1 and G#1, the low E string's first, second and fourth frets, which no other string reaches.
const LOW_F: f64 = 41.0;
const LOW_F_SHARP: f64 = 42.0;
const LOW_G_SHARP: f64 = 44.0;
/// The low E string.
const LOW_E_STRING: usize = 0;
/// Where notes start and end, in sixteenths.
const FIRST_ENDS: i128 = 8;
const SECOND_STARTS: i128 = 4;
const SECOND_ENDS: i128 = 12;
/// How long the playing runs, in seconds.
const PLAYED_SECONDS: f64 = 2.4;
/// When two notes struck together are read, in seconds, and how far under the one heard the other must be.
const READ_FROM: f64 = 0.2;
const READ_TO: f64 = 1.1;
/// How long a window the note before is read over, in seconds.
const CUT_WINDOW: f64 = 0.3;
const ONE_HEARD_DECIBELS: f64 = 20.0;
/// How long before a note's end its level is read, how long after its end it must have fallen silent, both in
/// seconds, over windows of LEVEL_WINDOW, and by how much, in decibels.
const BEFORE_END: f64 = 0.02;
const SILENT_AFTER: f64 = 0.1;
const LEVEL_WINDOW: f64 = 0.01;
const FALLEN_DECIBELS: f64 = 30.0;
/// How long after a note on its string starts the note before is read, in seconds, and how far it must have fallen.
const CUT_AFTER: f64 = 0.1;
const CUT_DECIBELS: f64 = 20.0;
/// How hard a note whose partials are read is picked, from 0 to 1, how long it lasts, in sixteenths, and when each
/// partial is read, in seconds, over windows of PARTIAL_WINDOW: one second apart.
const BRIGHT_TOUCH: LineTouch = LineTouch { velocity: 0.8, tempo: LINE_TEMPO };
const BRIGHT_ENDS: i128 = 12;
const PARTIAL_FROM: f64 = 0.1;
const PARTIAL_TO: f64 = 1.1;
const PARTIAL_WINDOW: f64 = 0.1;
/// How far apart the frequencies are that a partial is looked for at, in hertz.
const LOOKED_APART: f64 = 1.0;
/// A2, the G string at its second fret, with its frequency, in hertz, and E3, the open high E string.
const FRETTED_A: f64 = 57.0;
const FRETTED_A_HERTZ: f64 = 220.0;
const OPEN_E: f64 = 64.0;
/// A frequency in the band that makes a string sound bright, in hertz.
const BRIGHT_HERTZ: f64 = 3300.0;

/// A partial of a note as it rings: the note's pitch, the frequency the partial is nearest to, in hertz, and how far it
/// falls in a second at the least and at the most, in decibels.
struct RingingPartial {
    pitch: f64,
    near: f64,
    least_fall: f64,
    most_fall: f64,
}

/// The bright partial of a fretted and of an open string, and the first partial of the fretted one.
const RINGING_PARTIALS: [RingingPartial; 3] = [
    RingingPartial { pitch: FRETTED_A, near: BRIGHT_HERTZ, least_fall: 22.0, most_fall: 32.0 },
    RingingPartial { pitch: OPEN_E, near: BRIGHT_HERTZ, least_fall: 22.0, most_fall: 30.0 },
    RingingPartial { pitch: FRETTED_A, near: FRETTED_A_HERTZ, least_fall: 4.5, most_fall: 5.7 },
];

/// A Guitar at its defaults.
fn electric() -> Instrument {
    instrument(sound(&[(OSCILLATORS, sound(&[(spec::TYPE, text(NAME))]))]))
}

/// The energy at a pitch in a playing between two times, in seconds.
fn energy_at(playing: &[f32], (from, to): (f64, f64), pitch: f64) -> f64 {
    let wide: Vec<f64> =
        between(playing, from, to).iter().map(|sample| f64::from(*sample)).collect();
    energy_of_bin(&wide, frequency_of(pitch))
}

/// The power of the partial nearest a frequency, of a note whose partials are some hertz apart, in the window from a
/// time, in seconds: the strongest frequency within half that distance, since a string's stiffness and its swing move
/// its partials.
fn partial_power(playing: &[f32], near: f64, partials_apart: f64, from: f64) -> f64 {
    let window = between(playing, from, from + PARTIAL_WINDOW);
    let looked_at = (partials_apart / LOOKED_APART) as usize;
    let lowest = near - partials_apart / 2.0;
    (0..=looked_at)
        .map(|step| power_at(window, lowest + step as f64 * LOOKED_APART))
        .fold(0.0, f64::max)
}

#[test]
fn two_notes_only_one_string_reaches_struck_together_sound_one_of_them() {
    let guitar = electric();
    let chord = [line_note(LOW_F, 0, FIRST_ENDS), line_note(LOW_F_SHARP, 0, FIRST_ENDS)];
    let places = placed_line(&guitar, &chord);
    for marks in &places {
        assert_eq!(marks.style.place.map(LanePlace::lane), Some(LOW_E_STRING));
    }
    let playing = played_line(&guitar, &chord, PLAYED_SECONDS);
    let read = (READ_FROM, READ_TO);
    let (f, f_sharp) = (energy_at(&playing, read, LOW_F), energy_at(&playing, read, LOW_F_SHARP));
    let apart = decibels(f.max(f_sharp), f.min(f_sharp));
    assert!(apart >= ONE_HEARD_DECIBELS, "the two notes are only {apart} dB apart");
}

#[test]
fn a_note_that_ends_falls_silent_within_a_tenth_of_a_second() {
    let guitar = electric();
    let playing = played_line(&guitar, &[line_note(LOW_F, 0, FIRST_ENDS)], PLAYED_SECONDS);
    let end = FIRST_ENDS as f64 * SIXTEENTH;
    let level = |from: f64| energy_of(between(&playing, from, from + LEVEL_WINDOW));
    let fallen = decibels(level(end - BEFORE_END), level(end + SILENT_AFTER));
    assert!(
        fallen >= FALLEN_DECIBELS,
        "the note fell only {fallen} dB by {SILENT_AFTER} s after its end"
    );
}

#[test]
fn a_note_on_a_string_that_still_sounds_cuts_the_note_before_off() {
    let guitar = electric();
    let line =
        [line_note(LOW_F, 0, FIRST_ENDS), line_note(LOW_G_SHARP, SECOND_STARTS, SECOND_ENDS)];
    let places = placed_line(&guitar, &line);
    let lane = |index: usize| places[index].style.place.map(LanePlace::lane);
    assert_eq!(lane(0), lane(1), "both notes are on the low E string");
    let playing = played_line(&guitar, &line, PLAYED_SECONDS);
    let second = SECOND_STARTS as f64 * SIXTEENTH;
    let before = energy_at(&playing, (second - CUT_WINDOW, second), LOW_F);
    let cut_from = second + CUT_AFTER;
    let after = energy_at(&playing, (cut_from, cut_from + CUT_WINDOW), LOW_F);
    let cut = decibels(before, after);
    assert!(cut >= CUT_DECIBELS, "the note before falls only {cut} dB");
}

#[test]
fn a_fretted_string_rings_as_bright_as_an_open_one() {
    let guitar = electric();
    for RingingPartial { pitch, near, least_fall, most_fall } in RINGING_PARTIALS {
        let line = [line_note(pitch, 0, BRIGHT_ENDS)];
        let playing = played_line_with(&guitar, &line, PLAYED_SECONDS, BRIGHT_TOUCH);
        let power = |from: f64| partial_power(&playing, near, frequency_of(pitch), from);
        let fall = decibels(power(PARTIAL_FROM), power(PARTIAL_TO));
        assert!(
            (least_fall..=most_fall).contains(&fall),
            "pitch {pitch}: its partial near {near} Hz falls {fall} dB in a second"
        );
    }
}
