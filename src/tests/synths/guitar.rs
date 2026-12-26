// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's techniques as a note brings them to the engine: a palm-muted note dark soon after its attack, the
//! more so the deeper the mute, and a bent note risen by Bend amount within Bend time.

use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::note_details::{NoteMarks, NoteStyle, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BEND_AMOUNT, BEND_TIME, HALF_STEP, NAME, PALM_MUTE_DEPTH,
};
use llamatron_synthesis::synth::oscillators::guitar::{BEND, PALM_MUTE};

use crate::synths::testing::{
    energy_of, energy_of_bin, engine_of, instrument, placed_marks, rendered, sound, struck, text,
    whole, RATE,
};

/// The note played: A below middle C, fretted on the G string at Position 0, so that it can be bent.
const PITCH: f64 = 57.0;
/// How long each playing runs, in seconds.
const PLAYED_SECONDS: f64 = 0.8;
/// The attack, in seconds, over which a palm-muted note is as loud as an open one, and how close, in decibels.
const ATTACK_SECONDS: f64 = 0.005;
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
/// A whole step and a half step, in semitones.
const WHOLE_STEP: f64 = 2.0;
const HALF_STEP_UP: f64 = 1.0;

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

/// The samples of a playing between two times, in seconds.
fn between(playing: &[f32], from: f64, to: f64) -> &[f32] {
    &playing[(from * RATE) as usize..(to * RATE) as usize]
}

/// The energy of the samples' highs: of their differences from one sample to the next, which rise with frequency.
fn highs_of(samples: &[f32]) -> f64 {
    let differences: Vec<f32> = samples.windows(PAIR).map(|pair| pair[1] - pair[0]).collect();
    energy_of(&differences)
}

/// How much louder one energy is than another, in decibels.
fn decibels(louder: f64, quieter: f64) -> f64 {
    DECIBELS_A_DECADE / 2.0 * (louder / quieter).log10()
}

/// The energy of samples at a pitch some semitones above the note's.
fn energy_above(samples: &[f32], semitones: f64) -> f64 {
    let wide: Vec<f64> = samples.iter().map(|sample| f64::from(*sample)).collect();
    energy_of_bin(&wide, frequency_of(PITCH + semitones))
}

#[test]
fn a_palm_muted_note_starts_as_loud_and_is_dark_soon_after_its_attack() {
    let plain = guitar(&[]);
    let open = played_with(&plain, Techniques::default());
    let muted = played_with(&plain, Techniques::default().with(PALM_MUTE));
    let attack = |playing: &[f32]| energy_of(between(playing, 0.0, ATTACK_SECONDS));
    let apart = decibels(attack(&open), attack(&muted)).abs();
    assert!(apart < SAME_ATTACK_DECIBELS, "the attacks are {apart} dB apart");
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
fn bend_amount_half_step_bends_a_half_step() {
    let sound = guitar(&[(BEND_AMOUNT, text(HALF_STEP))]);
    let bent = played_with(&sound, Techniques::default().with(BEND));
    let held = between(&bent, BENT_FROM, BENT_TO);
    assert!(energy_above(held, HALF_STEP_UP) > energy_above(held, WHOLE_STEP));
    assert!(energy_above(held, HALF_STEP_UP) > energy_above(held, 0.0));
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
