// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's strings, each sounding one note at a time, as a person plays them: two notes only one string reaches,
//! struck together, sound one of them; a note as long as written falls silent soon after its end; a note on a string
//! that still sounds cuts the note before off; and a fretted string stays as bright as an open one while it rings, and
//! a wound string nearly as bright as a plain one.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::LanePlace;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{NAME, STRINGS_RING, WRITTEN};

use crate::synths::guitar_lines::{
    between, decibels, line_note, placed_line, played_line, played_line_with, LineTouch,
    LINE_TEMPO, SIXTEENTH, STEP_TOUCH,
};
use crate::synths::guitar_plucks::{preset_named, BASS_FINGERSTYLE};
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
/// A whole note, in sixteenths.
const WHOLE_NOTE: i128 = 16;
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
const SILENT_AFTER: f64 = 0.25;
const LEVEL_WINDOW: f64 = 0.01;
const FALLEN_DECIBELS: f64 = 50.0;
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

/// The open A and low E strings, which are wound, with the A's frequency, in hertz; the A's bright partial and its
/// first; how much more its bright partial falls in a second than the open high E string's at the least, and how much
/// more the low E's falls than the A's, at the least and at the most, in decibels.
const OPEN_A: f64 = 45.0;
const OPEN_LOW_E: f64 = 40.0;
const OPEN_A_HERTZ: f64 = 110.0;
const WOUND_PARTIALS: [RingingPartial; 2] = [
    RingingPartial { pitch: OPEN_A, near: BRIGHT_HERTZ, least_fall: 30.0, most_fall: 37.0 },
    RingingPartial { pitch: OPEN_A, near: OPEN_A_HERTZ, least_fall: 1.4, most_fall: 2.2 },
];
const WOUND_FASTER_DECIBELS: f64 = 2.0;
const LOWEST_FASTER_DECIBELS: RangeInclusive<f64> = 9.0..=13.0;
/// The bright partial of a fretted and of an open plain string, and the first partial of the fretted one.
const PLAIN_PARTIALS: [RingingPartial; 3] = [
    RingingPartial { pitch: FRETTED_A, near: BRIGHT_HERTZ, least_fall: 22.0, most_fall: 32.0 },
    RingingPartial { pitch: OPEN_E, near: BRIGHT_HERTZ, least_fall: 22.0, most_fall: 30.0 },
    RingingPartial { pitch: FRETTED_A, near: FRETTED_A_HERTZ, least_fall: 4.5, most_fall: 5.7 },
];

/// A Guitar with some of its own settings, the others at their defaults.
fn electric_with(own: &[(&str, Data)]) -> Instrument {
    let mut pairs = vec![(spec::TYPE, text(NAME))];
    pairs.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// A Guitar at its defaults.
fn electric() -> Instrument {
    electric_with(&[])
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
fn a_note_as_long_as_written_falls_silent_within_a_quarter_of_a_second_of_its_end() {
    let guitar = electric_with(&[(STRINGS_RING, text(WRITTEN))]);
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

/// How far the partial nearest a frequency falls in a second of a note of a pitch, in decibels.
fn partial_fall(pitch: f64, near: f64) -> f64 {
    let line = [line_note(pitch, 0, BRIGHT_ENDS)];
    let playing = played_line_with(&electric(), &line, PLAYED_SECONDS, BRIGHT_TOUCH);
    fall_until(&playing, pitch, near, PARTIAL_TO)
}

/// How far the partial nearest a frequency falls until a time, in seconds, in a playing of one note of a pitch, in
/// decibels.
fn fall_until(playing: &[f32], pitch: f64, near: f64, until: f64) -> f64 {
    let power = |from: f64| partial_power(playing, near, frequency_of(pitch), from);
    decibels(power(PARTIAL_FROM), power(until))
}

/// Assert that each partial falls in a second by as much as it is to.
fn assert_falls(partials: &[RingingPartial]) {
    for RingingPartial { pitch, near, least_fall, most_fall } in partials {
        let fall = partial_fall(*pitch, *near);
        assert!(
            (*least_fall..=*most_fall).contains(&fall),
            "pitch {pitch}: its partial near {near} Hz falls {fall} dB in a second"
        );
    }
}

#[test]
fn a_fretted_string_rings_as_bright_as_an_open_one() {
    assert_falls(&PLAIN_PARTIALS);
}

#[test]
fn a_round_wound_string_loses_its_highs_a_little_faster_than_a_plain_one() {
    assert_falls(&WOUND_PARTIALS);
    let bright_fall = |pitch: f64| partial_fall(pitch, BRIGHT_HERTZ);
    let open_a = bright_fall(OPEN_A);
    let faster = open_a - bright_fall(OPEN_E);
    assert!(faster >= WOUND_FASTER_DECIBELS, "the wound string's falls only {faster} dB more");
    let lowest = bright_fall(OPEN_LOW_E) - open_a;
    assert!(LOWEST_FASTER_DECIBELS.contains(&lowest), "the lowest string's falls {lowest} dB more");
}

/// How far the twentieth partial of a round wound bass string falls in half a second, in decibels.
const RUBBED_FALL_DECIBELS: RangeInclusive<f64> = 19.5..=23.5;

#[test]
fn a_round_wound_bass_string_loses_its_twentieth_partial_as_its_winding_rubs() {
    let (open_e, twentieth, half_a_second_on) = (28.0, 877.0, 0.6);
    let bass = preset_named(BASS_FINGERSTYLE);
    let line = [line_note(open_e, 0, WHOLE_NOTE)];
    let playing = played_line_with(&bass, &line, 1.0, STEP_TOUCH);
    let fall = fall_until(&playing, open_e, twentieth, half_a_second_on);
    assert!(
        RUBBED_FALL_DECIBELS.contains(&fall),
        "its partial near {twentieth} Hz falls {fall} dB"
    );
}
