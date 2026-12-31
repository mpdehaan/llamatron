// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's Duo, played as playback writes its sound: with two keys held each oscillator plays its own, and the voice ends
//! with the last of them.

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, ENVELOPES, OSCILLATORS};
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    cents, engine_of, hertz_of, instrument, mono, rendered, sound, squared, struck, text, typed,
    whole, RATE,
};

/// How long after one key the next goes down or comes up, how long after the last its sound is read, and for how long, in
/// seconds.
const SETTLING_SECONDS: f64 = 0.5;
const READ_SECONDS: f64 = 0.3;
/// The level an oscillator is heard at, and none, in percent.
const STARTING_LEVEL: i128 = 70;
const NONE: i128 = 0;
/// Env1 at full while the key is held: its attack, decay and release in milliseconds, and its sustain in percent.
const QUICK_MS: i128 = 1;
const SHORT_RELEASE_MS: i128 = 50;
const FULL: i128 = 100;
/// How near a key's pitch each oscillator must come, in cents.
const ON_ITS_KEY_CENTS: f64 = 15.0;
/// How much quieter than a held key the stretch after the last key is let go must be.
const LET_GO_QUIETER: f64 = 1e-6;
/// The keys, C and the G over it.
const C: f64 = 48.0;
const G: f64 = 55.0;

/// The one of Growl's two oscillators that is heard.
#[derive(Clone, Copy)]
enum HeardOscillator {
    Osc1,
    Osc2,
}

/// Whether each of Growl's two oscillators plays a key of its own.
#[derive(Clone, Copy, PartialEq)]
enum DuoSwitch {
    On,
    Off,
}

/// Growl with one of its oscillators heard in tune, with no Drift and no filter, Env1 at full while a key is held, Duo on
/// or off.
fn growl_with(heard: HeardOscillator, duo: DuoSwitch) -> PlayedInstrument {
    let (level1, level2) = match heard {
        HeardOscillator::Osc1 => (STARTING_LEVEL, NONE),
        HeardOscillator::Osc2 => (NONE, STARTING_LEVEL),
    };
    let oscillators = sound(&[
        (spec::TYPE, text(growl::NAME)),
        (growl::DUO, Data::Bool(duo == DuoSwitch::On)),
        (growl::LEVEL1, whole(level1)),
        (growl::LEVEL2, whole(level2)),
        (growl::DETUNE, whole(NONE)),
        (growl::DRIFT, whole(NONE)),
    ]);
    let env1 = sound(&[
        (spec::TYPE, text(spec::ADSR)),
        (spec::ATTACK, whole(QUICK_MS)),
        (spec::DECAY, whole(QUICK_MS)),
        (spec::SUSTAIN, whole(FULL)),
        (spec::RELEASE, whole(SHORT_RELEASE_MS)),
    ]);
    instrument(sound(&[
        (OSCILLATORS, oscillators),
        (ENVELOPES, list(vec![env1, typed(spec::NONE), typed(spec::NONE)])),
        (SoundWords::FILTER, typed(spec::NONE)),
    ]))
}

/// What an instrument plays of keys struck one after another, each held, then of keys let go one after another: the
/// stretch read after the last.
fn keys_played(played: &PlayedInstrument, keys: &[f64], let_go: &[f64]) -> Vec<f64> {
    let mut engine = engine_of(played);
    let apart = (SETTLING_SECONDS * RATE) as i64;
    let struck_keys = keys.iter().map(|key| (NOTE_ON, *key));
    let keys_up = let_go.iter().map(|key| (NOTE_OFF, *key));
    let events: Vec<(i64, f64)> = struck_keys.chain(keys_up).collect();
    for (place, (kind, key)) in events.iter().enumerate() {
        engine.schedule(EngineEvent { sample: place as i64 * apart, kind: *kind, ..struck(*key) });
    }
    let read_from = (events.len() as i64 * apart) as usize;
    let read_to = read_from + (READ_SECONDS * RATE) as usize;
    let (left, right) = rendered(&mut engine, read_to as i64);
    mono(&left, &right)[read_from..read_to].to_vec()
}

/// Assert that with Duo on, an oscillator plays one of the held keys at the pitch Osc 1 has on that key alone.
fn assert_plays(oscillator: HeardOscillator, key: f64, keys: &[f64]) {
    let hertz = |growl: PlayedInstrument, keys: &[f64]| hertz_of(&keys_played(&growl, keys, &[]));
    let with_duo = hertz(growl_with(oscillator, DuoSwitch::On), keys);
    let alone = hertz(growl_with(HeardOscillator::Osc1, DuoSwitch::Off), &[key]);
    let apart = cents(with_duo, alone);
    assert!(apart.abs() < ON_ITS_KEY_CENTS, "{apart} cents from {key} with {keys:?} held");
}

/// Duo on, C and G held in either order: Osc 1 plays G, the highest, and Osc 2 plays C, the lowest.
#[test]
fn with_duo_on_osc_one_plays_the_highest_key_and_osc_two_the_lowest() {
    for keys in [[C, G], [G, C]] {
        assert_plays(HeardOscillator::Osc1, G, &keys);
        assert_plays(HeardOscillator::Osc2, C, &keys);
    }
}

/// Duo on, C and G held: letting the last key go ends the voice, in either order.
#[test]
fn with_duo_on_letting_the_last_key_go_ends_the_voice() {
    let duo = growl_with(HeardOscillator::Osc1, DuoSwitch::On);
    let energy = |let_go: &[f64]| -> f64 {
        keys_played(&duo, &[C, G], let_go).into_iter().map(squared).sum()
    };
    let held = energy(&[]);
    for let_go in [[G, C], [C, G]] {
        let after = energy(&let_go);
        assert!(after < held * LET_GO_QUIETER, "silent after {let_go:?} let go: {after} of {held}");
    }
}
