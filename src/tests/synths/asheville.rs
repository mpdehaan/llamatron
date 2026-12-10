// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville, played as the tracker writes its sound: its drift makes oscillators in tune beat, and its oscillators
//! are moved one by one.

use llamatron_backend::constants::spec::ENVELOPES;
use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentRole, InstrumentSetting, ScaleSetting, TrackSetting,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec::{DRIFT, LFOS, OSCILLATORS};
use llamatron_synthesis::constants::{file_format, spec};
use llamatron_tests::sounds::{list, settings};
use llamatron_tests::test_names;

use crate::synths::testing::{
    differs, energy_of, instrument, played, route, sound, text, typed, whole, HELD_SECONDS, RATE,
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
            (SoundSetting::ENGINE, text(spec::ASHEVILLE)),
            (OSCILLATORS, sound(&oscillators)),
            (ENVELOPES, list(vec![held, typed(spec::NONE), typed(spec::NONE)])),
            (SoundSetting::FILTER, typed(spec::NONE)),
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
        let oscillator = |on: bool| settings(&[(file_format::LfoSetting::ON, Data::Bool(on))]);
        let sound = settings(&[
            (SoundSetting::ENGINE, Data::text(spec::ASHEVILLE)),
            (
                OSCILLATORS,
                settings(&[
                    (ScaleSetting::TYPE, Data::text(spec::ASHEVILLE)),
                    (OSCILLATORS, Data::List(vec![oscillator(true), oscillator(true)])),
                ]),
            ),
            (LFOS, Data::List(vec![settings(&[(file_format::LfoSetting::ON, Data::Bool(true))])])),
            (spec::MATRIX, Data::List(vec![route(lfo, destination, amount)])),
        ]);
        let instrument = settings(&[
            (FileLayout::NAME, Data::text(test_names::TRIED)),
            (FileLayout::KIND, Data::text(TrackSetting::BUILT_IN)),
            (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
            (InstrumentSetting::SOUND, sound),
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
