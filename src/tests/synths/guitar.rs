// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's techniques as a note brings them to the engine: a palm-muted note dark soon after its attack, the
//! more so the deeper the mute, and a bent note risen by Bend amount within Bend time.

use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{NoteMarks, NoteStyle, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BEND_AMOUNT, BEND_TIME, NAME, PALM_MUTE_DEPTH,
};
use llamatron_synthesis::synth::oscillators::guitar::{BEND, PALM_MUTE};

use crate::synths::guitar_lines::{between, decibels, highs_of};
use crate::synths::testing::{
    cents, energy_of, energy_of_bin, engine_of, instrument, largest_difference, pitch_near,
    placed_marks, rendered, route, slot_named, sound, struck, text, whole, RATE, VELOCITY,
};

/// The note played: A below middle C, fretted on the G string at Position 0, so that it can be bent.
const PITCH: f64 = 57.0;
/// How long each playing runs, in seconds.
const PLAYED_SECONDS: f64 = 0.8;
/// How long an attack is read, in seconds; how much harder a palm-muted note's is than an open one's, and how near an
/// open one's a dead note's is, in decibels.
const ATTACK_SECONDS: f64 = 0.005;
const HARDER_DECIBELS: std::ops::RangeInclusive<f64> = 3.0..=7.0;
const SAME_ATTACK_DECIBELS: f64 = 3.0;
/// When a palm-muted note's highs are read, in seconds, and how much quieter they must be, in decibels.
const DARK_FROM: f64 = 0.2;
const DARK_TO: f64 = 0.3;
const DARKER_DECIBELS: f64 = 20.0;
/// The shallow and the deep palm mute, in percent.
const SHALLOW: i128 = 30;
const DEEP: i128 = 100;
/// When a bent note's pitch is read once the bend is done, and a shortest and a longest bend, in milliseconds.
const BENT_FROM: f64 = 0.5;
const BENT_TO: f64 = 0.7;
const QUICK_BEND: i128 = 50;
const SLOW_BEND: i128 = 500;
/// When a bend is read while the slow one is still rising, in seconds.
const RISING_FROM: f64 = 0.06;
const RISING_TO: f64 = 0.12;
/// When a dead note is read after its attack, in seconds, and how far under its attack it must be by then, in
/// decibels: its pitch gone within a tenth of a second (the notes' 5.2).
const DEAD_FROM: f64 = 0.1;
const DEAD_TO: f64 = 0.15;
const DEAD_DECIBELS: f64 = 40.0;
/// The names of the techniques, as the Keyswitch Map shows them.
const DEAD_NOTE_NAME: &str = "Dead note";
const VIBRATO_NAME: &str = "Vibrato";
const BAR_VIBRATO_NAME: &str = "Bar vibrato";
const BAR_DIP_NAME: &str = "Bar dip";
/// How long a window a pitch is read in, and how far one window is from the next, in seconds.
const PITCH_WINDOW: f64 = 0.05;
const PITCH_STEP: f64 = 0.01;
/// Before when a vibrato has not started, and from when it is in, in seconds; how near the plain note's pitch a
/// steady note is, how far a vibrato must swing and how far a dip must fall, in cents; and after when a dip is done.
const VIBRATO_STARTS: f64 = 0.12;
const VIBRATO_IN: f64 = 0.4;
const STEADY_CENTS: f64 = 5.0;
/// How far under its note a finger's vibrato may read, in cents: the room that a reading of its pitch needs.
const MOST_UNDER_CENTS: f64 = 6.0;
const LEAST_SWING_CENTS: f64 = 15.0;
const DIPPED_CENTS: f64 = 60.0;
const DIP_DONE: f64 = 0.35;
/// How near the plain note's pitch a dipped note comes back, in cents: the string's partials, moved and back, read a
/// few cents apart from window to window.
const BACK_CENTS: f64 = 12.0;
/// A whole step, a half step and a step and a half, in semitones; a half step and a step and a half, and Bend
/// amount's most, in cents.
const WHOLE_STEP: f64 = 2.0;
const HALF_STEP_UP: f64 = 1.0;
const STEP_AND_A_HALF: f64 = 3.0;
const HALF_STEP_CENTS: i128 = 100;
const STEP_AND_A_HALF_CENTS: i128 = 300;
const MOST_BEND_CENTS: i128 = 300;
/// A Mod Matrix route's full amount, in percent, and how near two playings of the same bend are.
const FULL_ROUTE: i128 = 100;
/// The words a route to Osc / Bend amount and to Osc / Bend time saves.
const TO_BEND_AMOUNT: &str = spec::BEND_AMOUNT;
const TO_BEND_TIME: &str = spec::BEND_TIME;
const ROUTED_NEAR: f32 = 1e-3;

/// A Guitar sound with some of its own settings.
fn guitar(settings: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::TYPE, text(NAME))];
    pairs.extend(settings.iter().cloned());
    sound(&[(OSCILLATORS, sound(&pairs))])
}

/// What a sound plays of one note with techniques, held for the whole playing.
fn played_with(sound: &Data, techniques: Techniques) -> Vec<f32> {
    let guitar = instrument(sound.clone());
    let mut engine = engine_of(&guitar);
    let style = NoteStyle { techniques, ..NoteStyle::NONE };
    let marks = placed_marks(&guitar, PITCH, NoteMarks { style, ..NoteMarks::default() });
    engine.schedule(EngineEvent { details: marks.into(), ..struck(PITCH) });
    rendered(&mut engine, (PLAYED_SECONDS * RATE) as i64).0
}

/// The energy of samples at a pitch some semitones above the note's.
fn energy_above(samples: &[f32], semitones: f64) -> f64 {
    let wide: Vec<f64> = samples.iter().map(|sample| f64::from(*sample)).collect();
    energy_of_bin(&wide, frequency_of(PITCH + semitones))
}

#[test]
fn a_palm_muted_note_starts_harder_and_is_dark_soon_after_its_attack() {
    let plain = guitar(&[]);
    let open = played_with(&plain, Techniques::default());
    let muted = played_with(&plain, Techniques::default().with(PALM_MUTE));
    let attack = |playing: &[f32]| energy_of(between(playing, 0.0, ATTACK_SECONDS));
    let harder = decibels(attack(&muted), attack(&open));
    assert!(HARDER_DECIBELS.contains(&harder), "the muted attack is {harder} dB harder");
    let highs = |playing: &[f32]| highs_of(between(playing, DARK_FROM, DARK_TO));
    let darker = decibels(highs(&open), highs(&muted));
    assert!(darker >= DARKER_DECIBELS, "the muted note's highs are only {darker} dB quieter");
}

#[test]
fn a_deeper_palm_mute_is_shorter() {
    let muted = Techniques::default().with(PALM_MUTE);
    let lasting = |depth: i128| {
        let playing = played_with(&guitar(&[(PALM_MUTE_DEPTH, whole(depth))]), muted);
        energy_of(between(&playing, DARK_FROM, PLAYED_SECONDS))
    };
    let (shallow, deep) = (lasting(SHALLOW), lasting(DEEP));
    assert!(deep < shallow, "deep {deep} against shallow {shallow}");
}

#[test]
fn a_bent_note_rises_a_whole_step_and_stays_there() {
    let bent = played_with(&guitar(&[]), Techniques::default().with(BEND));
    let held = between(&bent, BENT_FROM, BENT_TO);
    assert!(energy_above(held, WHOLE_STEP) > energy_above(held, 0.0));
    assert!(energy_above(held, WHOLE_STEP) > energy_above(held, HALF_STEP_UP));
}

#[test]
fn bend_amount_in_cents_bends_a_half_step_at_100_and_a_step_and_a_half_at_300() {
    for (cents, risen) in
        [(HALF_STEP_CENTS, HALF_STEP_UP), (STEP_AND_A_HALF_CENTS, STEP_AND_A_HALF)]
    {
        let sound = guitar(&[(BEND_AMOUNT, whole(cents))]);
        let bent = played_with(&sound, Techniques::default().with(BEND));
        let held = between(&bent, BENT_FROM, BENT_TO);
        assert!(energy_above(held, risen) > energy_above(held, WHOLE_STEP), "{cents} cents");
        assert!(energy_above(held, risen) > energy_above(held, 0.0), "{cents} cents");
    }
}

/// A Guitar sound with some of its own settings and one Mod Matrix route from the velocity to a destination, all the
/// way.
fn routed_from_velocity(settings: &[(&str, Data)], destination: &str) -> Data {
    let mut routed = guitar(settings);
    routed.set(spec::MATRIX, Data::List(vec![route(spec::VELOCITY, destination, FULL_ROUTE)]));
    routed
}

#[test]
fn a_mod_matrix_route_to_bend_amount_bends_as_far_as_the_cents_it_moves_to() {
    let bend = Techniques::default().with(BEND);
    let routed =
        played_with(&routed_from_velocity(&[(BEND_AMOUNT, whole(0))], TO_BEND_AMOUNT), bend);
    let moved_to = (VELOCITY * MOST_BEND_CENTS as f64).round() as i128;
    let set = played_with(&guitar(&[(BEND_AMOUNT, whole(moved_to))]), bend);
    let difference = largest_difference(&routed, &set);
    assert!(difference < ROUTED_NEAR, "the routed bend is {difference} from the set one");
    let still = played_with(&guitar(&[(BEND_AMOUNT, whole(0))]), bend);
    assert!(largest_difference(&routed, &still) > ROUTED_NEAR, "the route moves the bend");
}

#[test]
fn a_mod_matrix_route_to_bend_time_slows_the_bend() {
    let bend = Techniques::default().with(BEND);
    let rising = |playing: &[f32]| {
        let early = between(playing, RISING_FROM, RISING_TO);
        energy_above(early, WHOLE_STEP) / energy_above(early, 0.0)
    };
    let quick = [(BEND_TIME, whole(QUICK_BEND))];
    let routed = played_with(&routed_from_velocity(&quick, TO_BEND_TIME), bend);
    let plain = played_with(&guitar(&quick), bend);
    assert!(rising(&plain) > rising(&routed), "the route lengthens the bend");
}

#[test]
fn a_quick_bend_time_reaches_its_top_before_a_slow_one() {
    let rising = |milliseconds: i128| {
        let playing = played_with(
            &guitar(&[(BEND_TIME, whole(milliseconds))]),
            Techniques::default().with(BEND),
        );
        let early = between(&playing, RISING_FROM, RISING_TO);
        energy_above(early, WHOLE_STEP) / energy_above(early, 0.0)
    };
    assert!(rising(QUICK_BEND) > rising(SLOW_BEND));
}

#[test]
fn a_dead_note_clicks_and_is_gone_within_a_tenth_of_a_second() {
    let plain = guitar(&[]);
    let open = played_with(&plain, Techniques::default());
    let dead_note = slot_named(&instrument(plain.clone()), DEAD_NOTE_NAME);
    let dead = played_with(&plain, Techniques::default().with(dead_note));
    let attack = |playing: &[f32]| energy_of(between(playing, 0.0, ATTACK_SECONDS));
    let apart = decibels(attack(&open), attack(&dead)).abs();
    assert!(apart < SAME_ATTACK_DECIBELS, "the attacks are {apart} dB apart");
    let after = |playing: &[f32]| energy_of(between(playing, DEAD_FROM, DEAD_TO));
    let gone = decibels(attack(&dead), after(&dead));
    assert!(gone >= DEAD_DECIBELS, "the dead note falls only {gone} dB by {DEAD_FROM} s");
    let rings = decibels(attack(&open), after(&open));
    assert!(rings < DEAD_DECIBELS, "the open note falls {rings} dB, as a dead one");
}

/// How far a note marked with a technique is from the plain note, in cents, in each window read from a time to the
/// end of the playing, each window's middle with it.
fn cents_from_plain(technique: &str, from: f64) -> Vec<(f64, f64)> {
    let plain = guitar(&[]);
    let slot = slot_named(&instrument(plain.clone()), technique);
    let marked = played_with(&plain, Techniques::default().with(slot));
    let open = played_with(&plain, Techniques::default());
    let hertz = frequency_of(PITCH);
    let mut read = Vec::new();
    let mut at = from;
    while at + PITCH_WINDOW <= PLAYED_SECONDS {
        let window = |playing: &[f32]| pitch_near(between(playing, at, at + PITCH_WINDOW), hertz);
        read.push((at + PITCH_WINDOW / 2.0, cents(window(&marked), window(&open))));
        at += PITCH_STEP;
    }
    read
}

/// The most and the least of the cents read.
fn swing(read: &[(f64, f64)]) -> (f64, f64) {
    let most = read.iter().map(|(_, cents)| *cents).fold(f64::MIN, f64::max);
    let least = read.iter().map(|(_, cents)| *cents).fold(f64::MAX, f64::min);
    (most, least)
}

#[test]
fn a_vibrato_note_swings_above_its_pitch_and_never_below_it() {
    let before = cents_from_plain(VIBRATO_NAME, 0.0);
    let steady = before.iter().filter(|(at, _)| *at < VIBRATO_STARTS);
    assert!(steady.clone().all(|(_, cents)| cents.abs() < STEADY_CENTS), "{before:?}");
    let (most, least) = swing(&cents_from_plain(VIBRATO_NAME, VIBRATO_IN));
    assert!(most >= LEAST_SWING_CENTS, "the vibrato rises only {most} cents");
    assert!(least >= -MOST_UNDER_CENTS, "the vibrato falls {least} cents under the note");
}

#[test]
fn a_bar_vibrato_note_swings_below_and_above_its_pitch() {
    let (most, least) = swing(&cents_from_plain(BAR_VIBRATO_NAME, VIBRATO_IN));
    assert!(most >= LEAST_SWING_CENTS / 2.0, "the bar vibrato rises only {most} cents");
    assert!(least <= -LEAST_SWING_CENTS / 2.0, "the bar vibrato falls only {least} cents");
}

#[test]
fn a_bar_dip_falls_and_comes_back_to_its_pitch() {
    let read = cents_from_plain(BAR_DIP_NAME, 0.0);
    let (_, deepest) = swing(&read);
    assert!(deepest <= -DIPPED_CENTS, "the dip falls only {deepest} cents");
    let back = read.iter().filter(|(at, _)| *at > DIP_DONE);
    assert!(back.clone().all(|(_, cents)| cents.abs() < BACK_CENTS), "{read:?}");
}
