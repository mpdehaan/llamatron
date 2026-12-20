// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone, played as playback writes its sound: DroneGate joins notes that touch into one held note, across a pattern's
//! passes and into the next pattern, in the engine and in the WAV export alike; its Glide moves the pitch with no glide
//! steps; it is stereo.

use llamatron_backend::constants::wire::event::{ALL_OFF, NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::file::constants::yaml_words;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_tests::set_text;
use llamatron_tests::sounds::{sent_spec, settings};

use crate::playing::fluidsynth_wav::exported_set;
use crate::synths::testing::{
    differs, instrument, sound, whole, CHUNK, HELD_SECONDS, PITCH, RATE, VELOCITY,
};

/// The scenario: one note held through each pass of a pattern, the first scene playing it twice.
const SCENARIO: &str = "playing/drone_held.yml";
const TWO_PASSES: &str = "patterns: [root, root]";
const ONE_LONG_NOTE: &str = "patterns: [long_root]";
const DRONE_TYPE: &str = "type: drone";
/// Where the first scene ends and the second's note starts, in seconds.
const NEXT_PATTERN_SECONDS: f64 = 8.0;
const STEREO: usize = 2;
/// A rest short enough to join the notes either side, and one long enough to end the first, in seconds.
const TOUCHING_REST: f64 = 0.01;
const LONG_REST: f64 = 0.1;
const FIFTH: f64 = 7.0;
/// The voice the first note strikes.
const FIRST_VOICE: u64 = 1;
/// How long the level is measured over, a hundredth of a second, and how many such stretches before a change and
/// around it.
const WINDOWS_A_SECOND: f64 = 100.0;
const WINDOWS_BEFORE: usize = 20;
const WINDOWS_AROUND: usize = 10;
/// The least share of the level before a change that each stretch around it keeps.
const LEAST_SHARE: f64 = 0.75;

/// The scenario with Drone's settings written into its oscillators and the first scene's patterns as given.
fn scenario(drone_settings: &str, first_scene: &str) -> Setlist {
    let text = set_text(SCENARIO)
        .replacen(DRONE_TYPE, &format!("{DRONE_TYPE}{drone_settings}"), 1)
        .replacen(TWO_PASSES, first_scene, 1);
    Setlist::read_text(&text).expect("the scenario reads")
}

/// A scenario's WAV export: its rate, and its samples two to a frame.
fn exported(drone_settings: &str, first_scene: &str) -> (u32, Vec<f64>) {
    exported_set(&scenario(drone_settings, first_scene))
}

/// Drone's settings as the scenario's oscillators line writes them, each a word and a value.
fn written(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(word, value)| format!(", {word}: {value}")).collect()
}

/// A note held through a pattern's two passes exports exactly as one note held across both: the second pass strikes
/// nothing again, its oscillators, motion and envelopes going on.
#[test]
fn a_note_held_through_a_patterns_passes_plays_as_one_long_note() {
    let (_, passes) = exported("", TWO_PASSES);
    let (_, long) = exported("", ONE_LONG_NOTE);
    assert_eq!(passes.len(), long.len());
    let most_apart = passes.iter().zip(&long).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(most_apart < f64::EPSILON, "{most_apart}");
}

/// With DroneGate off, each pass strikes its note again, its motion starting over.
#[test]
fn without_drone_gate_each_pass_strikes_its_note_again() {
    let off = written(&[(drone::GATE, yaml_words::FALSE)]);
    let single =
        |samples: Vec<f64>| samples.iter().map(|sample| *sample as f32).collect::<Vec<_>>();
    let passes = single(exported(&off, TWO_PASSES).1);
    let long = single(exported(&off, ONE_LONG_NOTE).1);
    assert!(differs(&passes, &long));
}

/// Into the next pattern's note, the drone does not dip: with its motion still, every hundredth of a second around the
/// change is as loud as the drone before it, within a quarter, while its pitch glides to the new note.
#[test]
fn a_held_drone_moves_into_the_next_patterns_note_without_a_dip() {
    let still = written(&[
        (drone::SWEEP, "0"),
        (drone::PULSE_AMOUNT, "0"),
        (drone::WANDER, "0"),
        (drone::ENV_AMOUNT, "0"),
    ]);
    let (rate, samples) = exported(&still, TWO_PASSES);
    let left: Vec<f64> = samples.iter().step_by(STEREO).copied().collect();
    let rate = f64::from(rate);
    let window = (rate / WINDOWS_A_SECOND) as usize;
    let boundary = (NEXT_PATTERN_SECONDS * rate) as usize;
    let level = |from: usize| {
        let stretch = &left[from..from + window];
        (stretch.iter().map(|sample| sample * sample).sum::<f64>() / window as f64).sqrt()
    };
    let before: f64 =
        (1..=WINDOWS_BEFORE).map(|place| level(boundary - place * window)).sum::<f64>()
            / WINDOWS_BEFORE as f64;
    let first = boundary - WINDOWS_AROUND * window;
    for place in 0..2 * WINDOWS_AROUND {
        let heard = level(first + place * window);
        assert!(heard > LEAST_SHARE * before, "{place}: {heard} against {before}");
    }
}

/// A Drone instrument with its own settings as given.
fn a_drone(own: &[(&str, Data)]) -> Instrument {
    let mut oscillators = vec![(spec::TYPE, Data::text(drone::NAME))];
    oscillators.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, settings(&oscillators))]))
}

/// What the engine played of an instrument given a note, then a second struck a rest after the first's end, with a stop
/// between them where asked: its left and right, and the voices sounding at the end.
struct EnginePlaying {
    left: Vec<f32>,
    right: Vec<f32>,
    sounding: Vec<(u64, f64)>,
}

/// Whether a stop falls between the two notes.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    Rest,
    Stop,
}

fn engine_played(instrument: &Instrument, rest: f64, between: Between) -> EnginePlaying {
    let spec = sent_spec(instrument);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    let held = (HELD_SECONDS * RATE) as i64;
    let second = held + (rest * RATE) as i64;
    let note = |sample: i64, kind: i64, pitch: f64| EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
    };
    engine.schedule(note(0, NOTE_ON, PITCH));
    engine.schedule(note(held, NOTE_OFF, PITCH));
    if between == Between::Stop {
        engine.schedule(note(held, ALL_OFF, PITCH));
    }
    engine.schedule(note(second, NOTE_ON, PITCH + FIFTH));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut playing = EnginePlaying { left: Vec::new(), right: Vec::new(), sounding: Vec::new() };
    let end = second + held;
    let mut start = 0;
    while start < end {
        engine.render(start, &mut left, &mut right);
        playing.left.extend_from_slice(&left);
        playing.right.extend_from_slice(&right);
        start += CHUNK as i64;
    }
    playing.sounding = engine.sounding();
    playing
}

/// A note starting within DroneGate's time of the last's end takes the held voice on at its own pitch.
#[test]
fn notes_that_touch_are_one_held_note() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Rest);
    assert_eq!(playing.sounding, vec![(FIRST_VOICE, PITCH + FIFTH)]);
}

/// A longer rest ends the held note: the next note strikes a voice of its own.
#[test]
fn a_longer_rest_ends_the_held_note() {
    let playing = engine_played(&a_drone(&[]), LONG_REST, Between::Rest);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// A stop ends the held note at once: a note right after it strikes afresh.
#[test]
fn a_stop_ends_the_held_note_at_once() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Stop);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// With DroneGate off, notes that touch are each struck.
#[test]
fn without_drone_gate_notes_that_touch_are_each_struck() {
    let off = a_drone(&[(drone::GATE, Data::Bool(false))]);
    let playing = engine_played(&off, TOUCHING_REST, Between::Rest);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// Glide moves the pitch to a joined note over its time, with no glide steps: a long Glide and none play the second
/// note differently.
#[test]
fn glide_moves_the_pitch_to_the_next_note_over_its_time() {
    let (none, long) = (0, 2_000);
    let joined = |glide: i128| {
        let drone = a_drone(&[(drone::GLIDE, whole(glide))]);
        engine_played(&drone, TOUCHING_REST, Between::Rest).left
    };
    assert!(differs(&joined(none), &joined(long)));
}

/// Drone is stereo: its left and right differ.
#[test]
fn a_drone_spreads_left_and_right() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Rest);
    assert!(differs(&playing.left, &playing.right));
}
