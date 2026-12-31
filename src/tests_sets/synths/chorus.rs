// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chorus, played as playback writes its sound: each circuit wavers a held note's pitch about its own, Slow keeps
//! the dry note and spreads its copies, and every setting of Slow changes what is heard.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::chorus::constants;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    differs, instrument, played, sound, text, whole, HELD_SECONDS, RATE,
};

/// Basic's one sine, alone or through the effects given.
fn sine_through(effects: Vec<Data>) -> Vec<f32> {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    played(&instrument(sound(&[(OSCILLATORS, oscillators), (EFFECTS, list(effects))])))
}

/// A Chorus block of a circuit with the settings given.
fn chorus(circuit: &str, pairs: &[(&str, Data)]) -> Data {
    let mut block = vec![(EFFECT, text(constants::NAME)), (constants::CIRCUIT, text(circuit))];
    block.extend(pairs.iter().cloned());
    sound(&block)
}

/// How long the lines' first copies take to come through, in seconds.
const SETTLED_SECONDS: f64 = 0.1;

/// How many times the held part of a playing crosses zero upward, from a tenth of a second in, once the lines' first
/// copies have come through.
fn crossings_while_held(playing: &[f32]) -> usize {
    let (settled, held) = ((RATE * SETTLED_SECONDS) as usize, (HELD_SECONDS * RATE) as usize);
    let pair = 2;
    playing[settled..held].windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// A held sine through each circuit changes its sound but not its pitch: it crosses zero as often as the dry sine
/// does, the lines bending it up as much as down.
#[test]
fn every_circuit_wavers_a_note_about_its_own_pitch() {
    let dry = sine_through(Vec::new());
    for circuit in constants::CIRCUITS {
        let wet = sine_through(vec![chorus(circuit, &[])]);
        assert!(differs(&dry, &wet), "{circuit}");
        let stray = 1;
        let (dry_crossings, wet_crossings) =
            (crossings_while_held(&dry), crossings_while_held(&wet));
        assert!(
            dry_crossings.abs_diff(wet_crossings) <= stray,
            "{circuit}: {dry_crossings} against {wet_crossings}"
        );
    }
}

/// Slow sounds apart from the Ensemble on a held note.
#[test]
fn slow_sounds_apart_from_the_ensemble() {
    let slow = sine_through(vec![chorus(constants::SLOW, &[])]);
    let ensemble = sine_through(vec![chorus(constants::ENSEMBLE_1, &[])]);
    assert!(differs(&slow, &ensemble));
}

/// Each of Slow's settings changes the sound when moved from its lowest to its highest, the others at their defaults.
#[test]
fn every_setting_of_slow_changes_the_sound() {
    let (lowest, highest) = (0, 100);
    let settings = [
        constants::SPEED,
        constants::DEPTH,
        constants::TONE,
        constants::AGE,
        constants::WIDTH,
        spec::MIX,
    ];
    let unheard: Vec<&str> = settings
        .into_iter()
        .filter(|setting| {
            let at = |value: i128| {
                sine_through(vec![chorus(constants::SLOW, &[(*setting, whole(value))])])
            };
            !differs(&at(lowest), &at(highest))
        })
        .collect();
    assert!(unheard.is_empty(), "these settings change nothing: {unheard:?}");
}
