// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's note, played as playback writes its sound: notes that touch are one held note, which a longer rest and a stop
//! end.

use llamatron_backend::constants::wire::event::{ALL_OFF, NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::EngineEvent;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_tests_sound::synth_playing::{
    engine_of, instrument, rendered, sound, struck, typed, HELD_SECONDS, PITCH, RATE,
};

/// A rest short enough to join the notes either side, and one long enough to end the first, in seconds.
const TOUCHING_REST: f64 = 0.01;
const LONG_REST: f64 = 0.1;
const FIFTH: f64 = 7.0;
/// The voice the first note strikes.
const FIRST_VOICE: u64 = 1;

/// Whether a stop falls between the two notes.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    Rest,
    Stop,
}

/// The voices of Drone that sound at the end, each with its pitch, of a note and a second a fifth above it, struck a rest
/// after the first's end, with a stop between them where asked.
fn sounding_after(rest: f64, between: Between) -> Vec<(u64, f64)> {
    let mut engine = engine_of(&instrument(sound(&[(OSCILLATORS, typed(drone::NAME))])));
    let held = (HELD_SECONDS * RATE) as i64;
    let second = held + (rest * RATE) as i64;
    let note = |sample: i64, kind: i64, pitch: f64| EngineEvent { sample, kind, ..struck(pitch) };
    engine.schedule(struck(PITCH));
    engine.schedule(note(held, NOTE_OFF, PITCH));
    if between == Between::Stop {
        engine.schedule(note(held, ALL_OFF, PITCH));
    }
    engine.schedule(note(second, NOTE_ON, PITCH + FIFTH));
    rendered(&mut engine, second + held);
    engine.sounding()
}

/// Whether the voice the first note struck still sounds.
fn has_first_voice(sounding: &[(u64, f64)]) -> bool {
    sounding.iter().any(|(voice, _)| *voice == FIRST_VOICE)
}

/// A note starting within a short time of the last's end takes the held voice on at its own pitch.
#[test]
fn notes_that_touch_are_one_held_note() {
    let sounding = sounding_after(TOUCHING_REST, Between::Rest);
    assert_eq!(sounding, vec![(FIRST_VOICE, PITCH + FIFTH)]);
}

/// A longer rest ends the held note: the next note strikes a voice of its own.
#[test]
fn a_longer_rest_ends_the_held_note() {
    let sounding = sounding_after(LONG_REST, Between::Rest);
    assert!(!has_first_voice(&sounding), "{sounding:?}");
}

/// A stop ends the held note at once: a note right after it strikes afresh.
#[test]
fn a_stop_ends_the_held_note_at_once() {
    let sounding = sounding_after(TOUCHING_REST, Between::Stop);
    assert!(!has_first_voice(&sounding), "{sounding:?}");
}
