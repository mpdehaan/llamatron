// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville, played as playback writes its sound: its drift makes oscillators in tune beat, its oscillators are moved
//! one by one, each oscillator's sub sounds at a Sub level of its own, and each oscillator plays a Sine.

use std::f64::consts::TAU;

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, ScaleWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{DRIFT, ENVELOPES, LFOS, OSCILLATORS};
use llamatron_synthesis::constants::{file_format, spec};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::{list, settings};
use llamatron_tests::test_names;

use crate::synths::testing::{
    differs, energy_of, energy_of_bin, held_for, instrument, mono, played, route, sound, text,
    typed, whole, HELD_SECONDS, PITCH, RATE,
};

const WINDOWS_A_SECOND: f64 = 50.0;

const SETTLING_WINDOWS: usize = 5;

const STEADY_SWING: f64 = 1.1;

const BEATING_SWING: f64 = 1.3;

/// The loudness of each fiftieth of a second of the held part of a note, as the root of its mean square.
fn window_levels(samples: &[f32]) -> Vec<f64> {
    let window = (RATE / WINDOWS_A_SECOND) as usize;
    let held = (HELD_SECONDS * RATE) as usize;
    let settled = window * SETTLING_WINDOWS;
    samples[settled..held]
        .chunks(window)
        .map(|chunk| (energy_of(chunk) / chunk.len() as f64).sqrt())
        .collect()
}

/// Asheville's three oscillators set in tune beat against each other with Drift up, as three analog oscillators do,
/// each wandering and jittering on its own, and hold one steady level with Drift at nothing.
#[test]
fn ashevilles_drift_makes_oscillators_in_tune_beat() {
    let (full_sustain, short_release_ms) = (100, 50);
    let eight_foot = 8;
    let drifting = |drift: i128| {
        let mut oscillators = vec![(spec::TYPE, text(spec::ASHEVILLE)), (DRIFT, whole(drift))];
        for (range, wave, tune) in [
            (spec::OSC1_RANGE, spec::OSC1_WAVE, spec::OSC1_TUNE),
            (spec::OSC2_RANGE, spec::OSC2_WAVE, spec::OSC2_TUNE),
            (spec::OSC3_RANGE, spec::OSC3_WAVE, spec::OSC3_TUNE),
        ] {
            oscillators.extend([
                (range, whole(eight_foot)),
                (wave, text(spec::SAW)),
                (tune, whole(0)),
            ]);
        }
        let held = sound(&[
            (spec::TYPE, text(spec::ADSR)),
            (spec::ATTACK, whole(1)),
            (spec::DECAY, whole(0)),
            (spec::SUSTAIN, whole(full_sustain)),
            (spec::RELEASE, whole(short_release_ms)),
        ]);
        sound(&[
            (OSCILLATORS, sound(&oscillators)),
            (ENVELOPES, list(vec![held, typed(spec::NONE), typed(spec::NONE)])),
            (SoundWords::FILTER, typed(spec::NONE)),
        ])
    };
    let swing = |drift: i128| {
        let levels = window_levels(&played(&instrument(drifting(drift))));
        let (most, least) = levels.iter().fold((f64::MIN, f64::MAX), |(most, least), level| {
            (most.max(*level), least.min(*level))
        });
        most / least
    };
    let steady = swing(0);
    let drifting_by = 100;
    let beating = swing(drifting_by);
    // A window not lining up with the wave's cycle leaves a few percent even when nothing beats.
    assert!(steady < STEADY_SWING, "steady without Drift: {steady:.3}");
    assert!(beating > BEATING_SWING, "beating with Drift: {beating:.3}");
}

/// On Asheville, a route to one oscillator's Pitch moves that oscillator alone: Osc 1 / Pitch and Osc 2 / Pitch are
/// heard apart, and each is heard against no route at all.
#[test]
fn ashevilles_oscillators_are_moved_one_by_one() {
    let (amount, lfo) = (30, "lfo1");
    let asheville = |destination: &str, amount: i128| {
        let oscillator = |on: bool| settings(&[(file_format::LfoWords::ON, Data::Bool(on))]);
        let sound = settings(&[
            (
                OSCILLATORS,
                settings(&[
                    (ScaleWords::TYPE, Data::text(spec::ASHEVILLE)),
                    (OSCILLATORS, Data::List(vec![oscillator(true), oscillator(true)])),
                ]),
            ),
            (LFOS, Data::List(vec![settings(&[(file_format::LfoWords::ON, Data::Bool(true))])])),
            (spec::MATRIX, Data::List(vec![route(lfo, destination, amount)])),
        ]);
        let instrument = settings(&[
            (FileLayout::NAME, Data::text(test_names::TRIED)),
            (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::BUILT_IN)),
            (InstrumentWords::SOUND, sound),
        ]);
        played(&Instrument::from_data(&instrument).expect("the scenario's instrument is valid"))
    };
    let unmoved = asheville(spec::OSC1_PITCH, 0);
    let first = asheville(spec::OSC1_PITCH, amount);
    let second = asheville(spec::OSC2_PITCH, amount);
    assert!(
        differs(&unmoved, &first) && differs(&unmoved, &second),
        "each oscillator's Pitch is heard"
    );
    assert!(differs(&first, &second), "each moves its own oscillator");
}

/// Each oscillator's settings the tests of one oscillator set, Osc 1 to Osc 3.
const ONS: [&str; 3] = [spec::OSC1_ON, spec::OSC2_ON, spec::OSC3_ON];
const RANGES: [&str; 3] = [spec::OSC1_RANGE, spec::OSC2_RANGE, spec::OSC3_RANGE];
const WAVES: [&str; 3] = [spec::OSC1_WAVE, spec::OSC2_WAVE, spec::OSC3_WAVE];
const MIXES: [&str; 3] = [spec::OSC1_MIX, spec::OSC2_MIX, spec::OSC3_MIX];
const SUBS: [&str; 3] = [spec::OSC1_SUB, spec::OSC2_SUB, spec::OSC3_SUB];
const SUB_LEVELS: [&str; 3] = [spec::OSC1_SUB_LEVEL, spec::OSC2_SUB_LEVEL, spec::OSC3_SUB_LEVEL];
/// The footage that plays the note as written, the sub one octave under, and the levels heard, in percent.
const EIGHT_FOOT: i128 = 8;
const ONE_OCTAVE_DOWN: i128 = 1;
const FULL: i128 = 100;
const NONE: i128 = 0;
/// How long a note is held to be measured, and how long its start is left out, in seconds.
const MEASURED_SECONDS: f64 = 1.0;
const SETTLING_SECONDS: f64 = 0.1;

/// What Asheville plays of a note held at the test pitch, with no filter, Env1 held at full and Drift at nothing: one
/// oscillator at 8', the others off, with its own settings as given.
fn one_oscillator(place: usize, own: &[(&str, Data)]) -> Vec<f64> {
    let (quick_ms, short_release_ms) = (1, 50);
    let mut oscillators = vec![(spec::TYPE, text(spec::ASHEVILLE)), (DRIFT, whole(NONE))];
    for (other, on) in ONS.iter().enumerate() {
        oscillators.push((on, Data::Bool(other == place)));
    }
    oscillators.push((RANGES[place], whole(EIGHT_FOOT)));
    oscillators.extend(own.iter().cloned());
    let held = sound(&[
        (spec::TYPE, text(spec::ADSR)),
        (spec::ATTACK, whole(quick_ms)),
        (spec::DECAY, whole(quick_ms)),
        (spec::SUSTAIN, whole(FULL)),
        (spec::RELEASE, whole(short_release_ms)),
    ]);
    let tried = instrument(sound(&[
        (OSCILLATORS, sound(&oscillators)),
        (ENVELOPES, list(vec![held, typed(spec::NONE), typed(spec::NONE)])),
        (SoundWords::FILTER, typed(spec::NONE)),
    ]));
    let (left, right) = held_for(&tried, PITCH, SETTLING_SECONDS + MEASURED_SECONDS);
    mono(&left, &right).split_off((SETTLING_SECONDS * RATE) as usize)
}

/// The size of a sound's line at a frequency, read through a raised-cosine window so that a line beside it leaks in
/// little.
fn line_of(samples: &[f64], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let windowed: Vec<f64> = samples
        .iter()
        .enumerate()
        .map(|(place, sample)| sample * (1.0 - (TAU * place as f64 / length).cos()))
        .collect();
    energy_of_bin(&windowed, hertz).sqrt()
}

/// How loud one line stands against another, in decibels.
fn decibels_between(line: f64, against: f64) -> f64 {
    DECIBELS_A_DECADE * (line / against).log10()
}

/// The note's frequency and its sub's, an octave under.
fn note_hertz() -> f64 {
    frequency_of(PITCH)
}

fn sub_hertz() -> f64 {
    note_hertz() / 2.0
}

/// Each oscillator's sub sounds at its own Sub level with the oscillator's Mix at none, and is silent at a Sub level of
/// none.
#[test]
fn a_sub_sounds_at_its_own_level_whatever_its_oscillators_mix() {
    let least_heard = 1e-3;
    for place in 0..ONS.len() {
        let sub_at = |level: i128| {
            let own = [
                (MIXES[place], whole(NONE)),
                (SUBS[place], whole(ONE_OCTAVE_DOWN)),
                (SUB_LEVELS[place], whole(level)),
            ];
            line_of(&one_oscillator(place, &own), sub_hertz())
        };
        let heard = sub_at(FULL);
        assert!(heard > least_heard, "Osc {}: the sub at full, {heard}", place + 1);
        assert!(sub_at(NONE) < least_heard * heard, "Osc {}: the sub at none", place + 1);
    }
}

/// Each oscillator's Sub level sets how loud its sub sounds: half the level is about 6 dB under, below where the mixer
/// overloads.
#[test]
fn a_subs_level_sets_how_loud_it_sounds() {
    let (expected, within, louder, softer) = (-6.0, 0.5, 40, 20);
    for place in 0..ONS.len() {
        let sub_at = |level: i128| {
            let own = [
                (MIXES[place], whole(NONE)),
                (SUBS[place], whole(ONE_OCTAVE_DOWN)),
                (SUB_LEVELS[place], whole(level)),
            ];
            line_of(&one_oscillator(place, &own), sub_hertz())
        };
        let fall = decibels_between(sub_at(softer), sub_at(louder));
        assert!((fall - expected).abs() < within, "Osc {}: {fall:.2} dB", place + 1);
    }
}

/// Each oscillator plays a Sine: at a low Mix, under the mixer's overload, its second and third harmonics stand far
/// under its fundamental, where a triangle's third stands about 19 dB under.
#[test]
fn each_oscillator_plays_a_sine() {
    let (second, third, most_harmonic, low_mix) = (2.0, 3.0, -50.0, 20);
    for place in 0..ONS.len() {
        let own = [(WAVES[place], text(spec::SINE)), (MIXES[place], whole(low_mix))];
        let sine = one_oscillator(place, &own);
        let fundamental = line_of(&sine, note_hertz());
        for harmonic in [second, third] {
            let level = decibels_between(line_of(&sine, note_hertz() * harmonic), fundamental);
            assert!(level < most_harmonic, "Osc {}, harmonic {harmonic}: {level:.1} dB", place + 1);
        }
    }
}
