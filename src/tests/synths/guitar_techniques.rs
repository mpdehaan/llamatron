// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's techniques that change how a note starts, as a person plays them: Legato's hammer-on and pull-off on
//! the string of the note before, unpicked; a natural harmonic on the open string that sounds it; a squeal, the pinched
//! harmonic two octaves above its fret; and a tapped note.

use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{LanePlace, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_synthesis::synth::oscillators::guitar::PALM_MUTE;

use crate::synths::guitar_lines::{
    between, decibels, highs_of, line_note, pitch_at, placed_line, played_line, LineNote, SIXTEENTH,
};
use crate::synths::testing::{
    cents, energy_of, energy_of_bin, instrument, slot_named, sound, text,
};

/// The names of the techniques, as the Keyswitch Map shows them.
const LEGATO: &str = "Legato";
const HARMONIC: &str = "Harmonic";
const SQUEAL: &str = "Squeal";
const TAP: &str = "Tap";
/// Middle C and the D above it, on the B string's first and third frets at Position 0.
const MIDDLE_C: f64 = 60.0;
const D_ABOVE: f64 = 62.0;
/// The E above middle C, on the B string's fifth fret, which a slide from middle C reaches.
const E_ABOVE: f64 = 64.0;
/// Cents in a semitone, and how many semitones above where it starts a slide of four is halfway, between the frets it
/// passes.
const CENTS_A_SEMITONE: f64 = 100.0;
const HALFWAY_SEMITONES: (f64, f64) = (1.0, 3.0);
/// When a line's second note starts and ends, in sixteenths, and how long the line is played, in seconds.
const SECOND_STARTS: i128 = 4;
const SECOND_ENDS: i128 = 12;
const PLAYED_SECONDS: f64 = 1.6;
/// How long a note's attack is read, in seconds; when its pitch is read after it starts, in seconds, once a slur has
/// settled; and how near its note it must be, in cents.
const ATTACK_SECONDS: f64 = 0.010;
const PITCH_READ_AT: f64 = 0.06;
const IN_TUNE_CENTS: f64 = 25.0;
/// How much quieter in its highs a slurred attack is than a picked one, and how much quieter a tapped attack is, in
/// decibels.
const UNPICKED_DECIBELS: f64 = 6.0;
const TAPPED_DECIBELS: f64 = 1.0;
/// When a muted hammer-on's highs are read after it starts, in seconds, and how much darker than an open one.
const MUTED_FROM: f64 = 0.1;
const MUTED_TO: f64 = 0.3;
const MUTED_DECIBELS: f64 = 6.0;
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
/// A note tapped on the high E string's fifth fret, and the open high E string it pulls off to.
const TAPPED_A: f64 = 69.0;
const OPEN_HIGH_E: f64 = 64.0;
/// How long a single note is played, in sixteenths.
const NOTE_SIXTEENTHS: i128 = 8;

/// A Guitar at its defaults.
fn electric() -> Instrument {
    instrument(sound(&[(OSCILLATORS, sound(&[(spec::TYPE, text(NAME))]))]))
}

/// The techniques of a note marked with the named ones.
fn marked(played: &Instrument, names: &[&str]) -> Techniques {
    names
        .iter()
        .fold(Techniques::default(), |techniques, name| techniques.with(slot_named(played, name)))
}

/// Two notes, the second starting as the first ends, with its techniques.
fn two_notes(first: f64, second: f64, techniques: Techniques) -> Vec<LineNote> {
    vec![
        line_note(first, 0, SECOND_STARTS),
        LineNote { techniques, ..line_note(second, SECOND_STARTS, SECOND_ENDS) },
    ]
}

/// One note held for NOTE_SIXTEENTHS with its techniques.
fn one_note(pitch: f64, techniques: Techniques) -> Vec<LineNote> {
    vec![LineNote { techniques, ..line_note(pitch, 0, NOTE_SIXTEENTHS) }]
}

/// The seconds the second of two notes starts at.
fn second_start() -> f64 {
    SECOND_STARTS as f64 * SIXTEENTH
}

/// The energy of a note's attack's highs, from a time in seconds.
fn attack_highs(playing: &[f32], from: f64) -> f64 {
    highs_of(between(playing, from, from + ATTACK_SECONDS))
}

/// How far a playing is from a pitch, in cents, read a little after a time.
fn cents_off(playing: &[f32], from: f64, pitch: f64) -> f64 {
    cents(pitch_at(playing, from + PITCH_READ_AT, frequency_of(pitch)), frequency_of(pitch))
}

/// The energy of partials of a string's open pitch in a playing, read from a time to another.
fn partials_energy(playing: &[f32], (from, to): (f64, f64), open: f64, partials: &[usize]) -> f64 {
    let wide: Vec<f64> =
        between(playing, from, to).iter().map(|sample| f64::from(*sample)).collect();
    let partial = |n: &usize| energy_of_bin(&wide, frequency_of(open) * *n as f64);
    partials.iter().map(partial).sum()
}

#[test]
fn a_legato_note_above_the_last_is_hammered_on_its_string_unpicked() {
    let guitar = electric();
    let legato = marked(&guitar, &[LEGATO]);
    let line = two_notes(MIDDLE_C, D_ABOVE, legato);
    let places = placed_line(&guitar, &line);
    let lane = |index: usize| places[index].style.place.map(LanePlace::lane);
    assert_eq!(lane(0), lane(1), "the hammer-on is on the string of the note before");
    let hammered = played_line(&guitar, &line, PLAYED_SECONDS);
    let picked =
        played_line(&guitar, &two_notes(MIDDLE_C, D_ABOVE, Techniques::default()), PLAYED_SECONDS);
    let off = cents_off(&hammered, second_start(), D_ABOVE);
    assert!(off.abs() < IN_TUNE_CENTS, "the hammer-on is {off} cents from D");
    let quieter =
        decibels(attack_highs(&picked, second_start()), attack_highs(&hammered, second_start()));
    assert!(
        quieter >= UNPICKED_DECIBELS,
        "the hammer-on's attack is only {quieter} dB quieter in its highs"
    );
    let before = attack_highs(&hammered, second_start() - ATTACK_SECONDS);
    let after = attack_highs(&hammered, second_start());
    assert!(after <= before, "the highs rise from {before} to {after} at the hammer-on");
}

#[test]
fn a_legato_note_below_the_last_is_pulled_off_with_a_light_pluck() {
    let guitar = electric();
    let line = two_notes(D_ABOVE, MIDDLE_C, marked(&guitar, &[LEGATO]));
    let pulled = played_line(&guitar, &line, PLAYED_SECONDS);
    let picked =
        played_line(&guitar, &two_notes(D_ABOVE, MIDDLE_C, Techniques::default()), PLAYED_SECONDS);
    let off = cents_off(&pulled, second_start(), MIDDLE_C);
    assert!(off.abs() < IN_TUNE_CENTS, "the pull-off is {off} cents from C");
    let quieter =
        decibels(attack_highs(&picked, second_start()), attack_highs(&pulled, second_start()));
    assert!(
        quieter >= UNPICKED_DECIBELS,
        "the pull-off's attack is only {quieter} dB quieter in its highs"
    );
}

#[test]
fn palm_mute_and_legato_together_sound_a_muted_hammer_on() {
    let guitar = electric();
    let open = played_line(
        &guitar,
        &two_notes(MIDDLE_C, D_ABOVE, marked(&guitar, &[LEGATO])),
        PLAYED_SECONDS,
    );
    let muted_marks = marked(&guitar, &[LEGATO]).with(PALM_MUTE);
    let muted = played_line(&guitar, &two_notes(MIDDLE_C, D_ABOVE, muted_marks), PLAYED_SECONDS);
    let late = |playing: &[f32]| {
        highs_of(between(playing, second_start() + MUTED_FROM, second_start() + MUTED_TO))
    };
    let darker = decibels(late(&open), late(&muted));
    assert!(darker >= MUTED_DECIBELS, "the muted hammer-on is only {darker} dB darker");
    let off = cents_off(&muted, second_start(), D_ABOVE);
    assert!(off.abs() < IN_TUNE_CENTS, "the muted hammer-on is {off} cents from D");
}

#[test]
fn a_glide_into_a_note_on_the_same_string_slides_up_the_frets_unpicked() {
    let guitar = electric();
    let gliding = LineNote { glide: true, ..line_note(MIDDLE_C, 0, SECOND_STARTS) };
    let line = vec![gliding, line_note(E_ABOVE, SECOND_STARTS, SECOND_ENDS)];
    let places = placed_line(&guitar, &line);
    let lane = |index: usize| places[index].style.place.map(LanePlace::lane);
    assert_eq!(lane(0), lane(1), "the slide stays on its string");
    let slid = played_line(&guitar, &line, PLAYED_SECONDS);
    let picked_line = [line_note(MIDDLE_C, 0, SECOND_STARTS), line[1]];
    let picked = played_line(&guitar, &picked_line, PLAYED_SECONDS);
    let quieter =
        decibels(attack_highs(&picked, second_start()), attack_highs(&slid, second_start()));
    assert!(quieter >= UNPICKED_DECIBELS, "the slide's start is only {quieter} dB quieter");
    let halfway = second_start() + SIXTEENTH / 2.0 - PITCH_READ_AT;
    let passing = cents_off(&slid, halfway, MIDDLE_C) / CENTS_A_SEMITONE;
    let (least, most) = HALFWAY_SEMITONES;
    assert!(passing > least && passing < most, "halfway, the slide is {passing} semitones up");
    let arrived = cents_off(&slid, second_start() + SIXTEENTH, E_ABOVE);
    assert!(arrived.abs() < IN_TUNE_CENTS, "the slide ends {arrived} cents from E");
}

#[test]
fn a_harmonic_at_an_open_strings_octave_sounds_only_that_strings_even_partials() {
    let guitar = electric();
    let line = one_note(A_OCTAVE, marked(&guitar, &[HARMONIC]));
    let place = placed_line(&guitar, &line)[0].style.place;
    assert_eq!(place, Some(LanePlace::new(A_STRING, 0)), "played on the open A string");
    let playing = played_line(&guitar, &line, PLAYED_SECONDS);
    let read = (HARMONIC_FROM, HARMONIC_TO);
    let even = partials_energy(&playing, read, OPEN_A, &EVEN_PARTIALS);
    let odd = partials_energy(&playing, read, OPEN_A, &ODD_PARTIALS);
    let left = decibels(even, odd);
    assert!(left >= LEFT_DECIBELS, "the even partials are only {left} dB over the odd ones");
    let off = cents_off(&playing, HARMONIC_FROM, A_OCTAVE);
    assert!(off.abs() < IN_TUNE_CENTS, "the harmonic is {off} cents from A3");
}

#[test]
fn a_squeal_sounds_its_written_pitch_as_the_pinched_harmonic_two_octaves_above_its_fret() {
    let guitar = electric();
    let line = one_note(G_TWO_OCTAVES_UP, marked(&guitar, &[SQUEAL]));
    let place = placed_line(&guitar, &line)[0].style.place;
    assert_eq!(
        place,
        Some(LanePlace::new(G_STRING, 0)),
        "fretted two octaves below, on the open G string"
    );
    let playing = played_line(&guitar, &line, PLAYED_SECONDS);
    let read = (HARMONIC_FROM, HARMONIC_TO);
    let pinched = partials_energy(&playing, read, OPEN_G, &PINCHED_PARTIAL);
    let below = partials_energy(&playing, read, OPEN_G, &UNDER_PINCHED);
    let left = decibels(pinched, below);
    assert!(
        left >= LEFT_DECIBELS,
        "the pinched harmonic is only {left} dB over the partials below it"
    );
    let off = cents_off(&playing, HARMONIC_FROM, G_TWO_OCTAVES_UP);
    assert!(off.abs() < IN_TUNE_CENTS, "the squeal is {off} cents from its written pitch");
}

#[test]
fn a_tapped_note_starts_softer_than_a_picked_one_and_legato_after_it_pulls_off() {
    let guitar = electric();
    let tap = marked(&guitar, &[TAP]);
    let tapped = played_line(&guitar, &one_note(TAPPED_A, tap), PLAYED_SECONDS);
    let picked = played_line(&guitar, &one_note(TAPPED_A, Techniques::default()), PLAYED_SECONDS);
    let attack = |playing: &[f32]| energy_of(between(playing, 0.0, ATTACK_SECONDS));
    let softer = decibels(attack(&picked), attack(&tapped));
    assert!(softer >= TAPPED_DECIBELS, "the tapped attack is only {softer} dB softer");
    let line = vec![
        LineNote { techniques: tap, ..line_note(TAPPED_A, 0, SECOND_STARTS) },
        LineNote {
            techniques: marked(&guitar, &[LEGATO]),
            ..line_note(OPEN_HIGH_E, SECOND_STARTS, SECOND_ENDS)
        },
    ];
    let places = placed_line(&guitar, &line);
    let lane = |index: usize| places[index].style.place.map(LanePlace::lane);
    assert_eq!(lane(0), lane(1), "the pull-off is on the tapped string");
    let pulled = played_line(&guitar, &line, PLAYED_SECONDS);
    let off = cents_off(&pulled, second_start(), OPEN_HIGH_E);
    assert!(off.abs() < IN_TUNE_CENTS, "the pull-off from the tap is {off} cents from E");
}
