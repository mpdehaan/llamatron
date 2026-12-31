// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Grain, as Glitch Computer and Glitch1 play it: each choice changes the sound at every octave of the keyboard, and a
//! coarser choice changes it more.

use llamatron_synthesis::constants::spec::{
    self, GLITCH_COMPUTER, GLITCH_DRUM, GRAIN, OSCILLATORS,
};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_tests_sound::synth_playing::{
    held_for, instrument, mono, sound, squared, text, whole, RATE,
};

/// How long a note is held to be measured, and how long its start is left out, in seconds.
const MEASURED_SECONDS: f64 = 0.5;
const SETTLING_SECONDS: f64 = 0.05;

/// What a type plays of a note held at a pitch, with its Grain at a number of steps a cycle (0 for none), both sides
/// summed.
fn heard(oscillator_type: &str, grain: i128, pitch: f64) -> Vec<f64> {
    let oscillators = sound(&[(spec::TYPE, text(oscillator_type)), (GRAIN, whole(grain))]);
    let played = instrument(sound(&[(OSCILLATORS, oscillators)]));
    let (left, right) = held_for(&played, pitch, SETTLING_SECONDS + MEASURED_SECONDS);
    mono(&left, &right).split_off((SETTLING_SECONDS * RATE) as usize)
}

/// How much a Grain changes what a type plays at a pitch: the energy of the difference from the sound with none, in
/// decibels against the energy of that sound.
fn change_decibels(oscillator_type: &str, grain: i128, pitch: f64) -> f64 {
    let plain = heard(oscillator_type, 0, pitch);
    let grained = heard(oscillator_type, grain, pitch);
    let energy = |samples: &[f64]| samples.iter().map(|sample| squared(*sample)).sum::<f64>();
    let difference: Vec<f64> = plain.iter().zip(&grained).map(|(a, b)| b - a).collect();
    DECIBELS_A_DECADE * (energy(&difference) / energy(&plain)).log10()
}

/// The types that offer Grain, and its choices after none, finest first, in steps a cycle.
const TYPES: [&str; 2] = [GLITCH_COMPUTER, GLITCH_DRUM];
const GRAINS: [i128; 3] = [8, 4, 2];

/// The C of every octave from the lowest a bass plays to the top of a piano's keyboard.
const KEYBOARD: [f64; 8] = [24.0, 36.0, 48.0, 60.0, 72.0, 84.0, 96.0, 108.0];

/// Middle C, where the choices are compared with each other.
const MIDDLE_C: f64 = 60.0;

/// The least a Grain changes the sound by, in decibels of the difference against the sound: clearly heard.
const LEAST_CHANGE_DECIBELS: f64 = -30.0;

#[test]
fn every_grain_changes_the_sound_of_both_types_at_every_octave() {
    for oscillator_type in TYPES {
        for grain in GRAINS {
            for pitch in KEYBOARD {
                let change = change_decibels(oscillator_type, grain, pitch);
                assert!(
                    change > LEAST_CHANGE_DECIBELS,
                    "{oscillator_type}, Grain {grain} at {pitch}: {change:.1} dB"
                );
            }
        }
    }
}

#[test]
fn a_coarser_grain_changes_the_sound_more() {
    for oscillator_type in TYPES {
        let changes = GRAINS.map(|grain| change_decibels(oscillator_type, grain, MIDDLE_C));
        let rising = changes.iter().zip(&changes[1..]).all(|(finer, coarser)| finer < coarser);
        assert!(rising, "{oscillator_type}: {changes:?}");
    }
}
