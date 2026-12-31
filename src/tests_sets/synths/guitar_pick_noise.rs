// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scrape of the Guitar's pick on a string before a note that a key plays.

use std::time::Duration;

use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::oscillators::guitar::constants::{NAME, PICK_NOISE};
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sound::synth_playing::{energy_of, sound, text, whole};

use crate::synths::guitar_lines::between;
use crate::synths::held_keys::{guitar_set, lead_synth, playback_on, rendered_keys, CHANNELS};

/// The open low E string, how hard its key is struck, and how long it is down, in seconds.
const LOW_E: u8 = 40;
const VELOCITY: u8 = 100;
const DOWN_SECONDS: f64 = 0.6;
/// How long the pick is on the string before the note, in seconds.
const BEFORE_THE_NOTE: f64 = 0.007;
/// Pick noise at its most, in percent.
const FULL: i128 = 100;

/// What the key E1 plays on the low E string at a Pick noise.
fn key_at(pick_noise: i128) -> Vec<f32> {
    let guitar = sound(&[(TYPE, text(NAME)), (PICK_NOISE, whole(pick_noise))]);
    let document = guitar_set(built_in(sound(&[(OSCILLATORS, guitar)])));
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let struck = SoundingKey { note: LOW_E, velocity: VELOCITY };
    playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
    clock.advance(Duration::from_secs_f64(DOWN_SECONDS));
    playback.release_key(LOW_E);
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), DOWN_SECONDS);
    samples.iter().step_by(CHANNELS).copied().collect()
}

#[test]
fn a_key_has_its_picks_scrape_before_its_note() {
    let before = |pick_noise: i128| energy_of(between(&key_at(pick_noise), 0.0, BEFORE_THE_NOTE));
    assert!(before(FULL) > 0.0, "the scrape follows the key");
    assert!(before(0) == 0.0, "nothing sounds before the note without it");
}
