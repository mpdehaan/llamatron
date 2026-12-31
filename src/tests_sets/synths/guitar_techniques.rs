// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's techniques that change how a note starts, as a person plays them: Legato's hammer-on, on the string of
//! the note before; a natural harmonic on the open string that sounds it; and a squeal, the pinched harmonic two octaves
//! above its fret.

use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{LanePlace, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_tests_sets::instruments::slot_named;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{cents, energy_of_bin, instrument, sound, text};

use crate::synths::guitar_lines::{
    between, decibels, line_note, pitch_at, placed_line, played_line, LineNote, SIXTEENTH,
};

/// The names of the techniques, as the Keyswitch Map shows them.
const LEGATO: &str = "Legato";
const HARMONIC: &str = "Harmonic";
const SQUEAL: &str = "Squeal";
/// Middle C and the D above it, on the B string's first and third frets at Position 0.
const MIDDLE_C: f64 = 60.0;
const D_ABOVE: f64 = 62.0;
/// When a line's second note starts and ends, and how long a single note is, in sixteenths; and how long a line is
/// played, in seconds.
const SECOND_STARTS: i128 = 4;
const SECOND_ENDS: i128 = 12;
const NOTE_SIXTEENTHS: i128 = 8;
const PLAYED_SECONDS: f64 = 1.6;
/// When a note's pitch is read after it starts, in seconds, once a slur has settled; and how near its note it must be,
/// in cents.
const PITCH_READ_AT: f64 = 0.06;
const IN_TUNE_CENTS: f64 = 25.0;
/// When a harmonic is read after it starts, in seconds, once the touch over its node has let go, and how far under
/// the partials it leaves the others must be, in decibels.
const HARMONIC_FROM: f64 = 0.15;
const HARMONIC_TO: f64 = 0.5;
const LEFT_DECIBELS: f64 = 20.0;
/// A3, the octave of the open A string; G5, two octaves above the open G string; the open A string and the open G
/// string; the A string and the G string; and the partials of a natural harmonic at the octave and of a pinched one.
const A_OCTAVE: f64 = 57.0;
const G_TWO_OCTAVES_UP: f64 = 79.0;
const OPEN_A: f64 = 45.0;
const OPEN_G: f64 = 55.0;
const A_STRING: usize = 1;
const G_STRING: usize = 3;
const EVEN_PARTIALS: [usize; 3] = [2, 4, 6];
const ODD_PARTIALS: [usize; 3] = [1, 3, 5];
const PINCHED_PARTIAL: [usize; 1] = [4];
const UNDER_PINCHED: [usize; 3] = [1, 2, 3];

/// A Guitar at its defaults.
fn electric() -> PlayedInstrument {
    instrument(sound(&[(OSCILLATORS, sound(&[(spec::TYPE, text(NAME))]))]))
}

/// The techniques of a note marked with the named one.
fn marked(played: &PlayedInstrument, name: &str) -> Techniques {
    Techniques::default().with(slot_named(played, name))
}

/// One note held for NOTE_SIXTEENTHS with its techniques.
fn one_note(pitch: f64, techniques: Techniques) -> Vec<LineNote> {
    vec![LineNote { techniques, ..line_note(pitch, 0, NOTE_SIXTEENTHS) }]
}

/// How far a playing is from a pitch, in cents, read a little after a time.
fn cents_off(playing: &[f32], from: f64, pitch: f64) -> f64 {
    cents(pitch_at(playing, from + PITCH_READ_AT, frequency_of(pitch)), frequency_of(pitch))
}

/// How far some partials of a string's open pitch are over others in a harmonic it plays, in decibels.
fn partials_over(playing: &[f32], open: f64, left: &[usize], others: &[usize]) -> f64 {
    let window = between(playing, HARMONIC_FROM, HARMONIC_TO);
    let wide: Vec<f64> = window.iter().map(|sample| f64::from(*sample)).collect();
    let partial = |number: &usize| energy_of_bin(&wide, frequency_of(open) * *number as f64);
    let energy = |partials: &[usize]| partials.iter().map(partial).sum();
    decibels(energy(left), energy(others))
}

#[test]
fn a_legato_note_above_the_last_is_hammered_on_its_string_in_tune() {
    let guitar = electric();
    let techniques = marked(&guitar, LEGATO);
    let line = [
        line_note(MIDDLE_C, 0, SECOND_STARTS),
        LineNote { techniques, ..line_note(D_ABOVE, SECOND_STARTS, SECOND_ENDS) },
    ];
    let places = placed_line(&guitar, &line);
    let lane = |index: usize| places[index].style.place.map(LanePlace::lane);
    assert_eq!(lane(0), lane(1), "the hammer-on is on the string of the note before");
    let hammered = played_line(&guitar, &line, PLAYED_SECONDS);
    let off = cents_off(&hammered, SECOND_STARTS as f64 * SIXTEENTH, D_ABOVE);
    assert!(off.abs() < IN_TUNE_CENTS, "the hammer-on is {off} cents from D");
}

#[test]
fn a_harmonic_at_an_open_strings_octave_sounds_only_that_strings_even_partials() {
    let guitar = electric();
    let line = one_note(A_OCTAVE, marked(&guitar, HARMONIC));
    let place = placed_line(&guitar, &line)[0].style.place;
    assert_eq!(place, Some(LanePlace::new(A_STRING, 0)), "played on the open A string");
    let playing = played_line(&guitar, &line, PLAYED_SECONDS);
    let left = partials_over(&playing, OPEN_A, &EVEN_PARTIALS, &ODD_PARTIALS);
    assert!(left >= LEFT_DECIBELS, "the even partials are only {left} dB over the odd ones");
    let off = cents_off(&playing, HARMONIC_FROM, A_OCTAVE);
    assert!(off.abs() < IN_TUNE_CENTS, "the harmonic is {off} cents from A3");
}

#[test]
fn a_squeal_sounds_its_written_pitch_as_the_pinched_harmonic_two_octaves_above_its_fret() {
    let guitar = electric();
    let line = one_note(G_TWO_OCTAVES_UP, marked(&guitar, SQUEAL));
    let place = placed_line(&guitar, &line)[0].style.place;
    let fretted = "fretted two octaves below, on the open G string";
    assert_eq!(place, Some(LanePlace::new(G_STRING, 0)), "{fretted}");
    let playing = played_line(&guitar, &line, PLAYED_SECONDS);
    let left = partials_over(&playing, OPEN_G, &PINCHED_PARTIAL, &UNDER_PINCHED);
    assert!(left >= LEFT_DECIBELS, "the pinched harmonic is only {left} dB over those below it");
    let off = cents_off(&playing, HARMONIC_FROM, G_TWO_OCTAVES_UP);
    assert!(off.abs() < IN_TUNE_CENTS, "the squeal is {off} cents from its written pitch");
}
