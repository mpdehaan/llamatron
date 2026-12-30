// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp as a person plays it: with Env 1 set to none, a plain gate on the note, as a gate patched straight into an
//! amp would be, its edges rounded just enough never to click; the Clean amp's Amount adding harmonics at its level;
//! and an exponential Response heard on a slow attack.

use std::f64::consts::TAU;

use llamatron_model::objects::instrument::sound::Sound;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, ENVELOPES, OSCILLATORS};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::list;
use llamatron_tests::synth_playing::{
    energy_of, energy_of_bin, held_for, instrument, mono, played, sound, squared, text, typed,
    whole, with_sound, HELD_SECONDS, PITCH, RATE,
};

/// With Env 1 set to none, a synth sounds while its note is held, rising over a few milliseconds rather than at once,
/// and is silent soon after its note is let go: on or off, never a click.
#[test]
fn a_note_with_no_envelope_sounds_while_held_and_stops_without_a_click() {
    let (edge_seconds, after_release_seconds) = (0.001, 0.01);
    let plain = instrument(sound(&[]));
    let ungated = Sound::of(&plain).with_part_value(spec::ENV1, spec::TYPE, text(spec::NONE));
    let playing = played(&with_sound(&plain, &ungated));
    let held = (HELD_SECONDS * RATE) as usize;
    let edge = (edge_seconds * RATE) as usize;
    let loudest = playing[..held].iter().fold(0.0f32, |most, value| most.max(value.abs()));
    assert!(energy_of(&playing[held / 2..held]) > 0.0, "the held note sounds");
    let first = playing[..edge].iter().fold(0.0f32, |most, value| most.max(value.abs()));
    let half = 0.5;
    assert!(first < loudest * half, "it rises, not at once: {first} of {loudest}");
    let silent_from = held + (after_release_seconds * RATE) as usize;
    assert_eq!(energy_of(&playing[silent_from..]), 0.0, "silent after its release");
}

/// A Clean amp's Amount, and its Response, in percent; how long Env 1 takes to open a slow pad, in milliseconds.
const NONE: i128 = 0;
const FULL: i128 = 100;
const SLOW_ATTACK_MS: i128 = 2000;
/// How long a held note is left to settle before it is measured, and how long it is measured, in seconds.
const SETTLING_SECONDS: f64 = 0.1;
const MEASURED_SECONDS: f64 = 1.0;
/// The harmonics of a sine an Amp's curve adds, counted from the second.
const HARMONICS: std::ops::RangeInclusive<usize> = 2..=9;

/// What Basic's one sine plays through a Clean amp of an Amount and a Response, with no filter, Env 1 opening over an
/// attack and holding at full, both sides summed.
fn through_clean(amount: i128, response: i128, attack_ms: i128, seconds: f64) -> Vec<f64> {
    let (quick_ms, short_release_ms) = (1, 50);
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    let held = sound(&[
        (spec::TYPE, text(spec::ADSR)),
        (spec::ATTACK, whole(attack_ms)),
        (spec::DECAY, whole(quick_ms)),
        (spec::SUSTAIN, whole(FULL)),
        (spec::RELEASE, whole(short_release_ms)),
    ]);
    let amp = sound(&[
        (spec::TYPE, text(spec::CLEAN)),
        (spec::AMP_CHARACTER, whole(amount)),
        (spec::RESPONSE, whole(response)),
    ]);
    let tried = instrument(sound(&[
        (OSCILLATORS, oscillators),
        (ENVELOPES, list(vec![held, typed(spec::NONE), typed(spec::NONE)])),
        (SoundWords::FILTER, typed(spec::NONE)),
        (spec::AMP, amp),
    ]));
    let (left, right) = held_for(&tried, PITCH, seconds);
    mono(&left, &right)
}

/// What a Clean amp of an Amount plays of a held sine, once settled.
fn held_sine(amount: i128) -> Vec<f64> {
    let quick_ms = 1;
    let mut played = through_clean(amount, NONE, quick_ms, SETTLING_SECONDS + MEASURED_SECONDS);
    played.split_off((SETTLING_SECONDS * RATE) as usize)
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

/// How loud the harmonics an amp adds to a sine stand against its fundamental, in decibels.
fn harmonics_decibels(samples: &[f64]) -> f64 {
    let fundamental = frequency_of(PITCH);
    let added: f64 =
        HARMONICS.map(|harmonic| squared(line_of(samples, fundamental * harmonic as f64))).sum();
    DECIBELS_A_DECADE * (added.sqrt() / line_of(samples, fundamental)).log10()
}

/// The level of a sound, the root of its mean square, in decibels against another's.
fn level_against(samples: &[f64], other: &[f64]) -> f64 {
    let mean_square =
        |samples: &[f64]| samples.iter().map(|s| squared(*s)).sum::<f64>() / samples.len() as f64;
    DECIBELS_A_DECADE * (mean_square(samples) / mean_square(other)).sqrt().log10()
}

/// The Amounts a Clean amp is heard at, rising.
const AMOUNTS: [i128; 3] = [25, 50, FULL];

/// A Clean amp's Amount adds more harmonics to a held sine as it rises, at full within 12 dB of the fundamental.
#[test]
fn a_clean_amps_amount_adds_more_harmonics_as_it_rises() {
    let most_at_full = -12.0;
    let added = AMOUNTS.map(|amount| harmonics_decibels(&held_sine(amount)));
    let rising = added.iter().zip(&added[1..]).all(|(lower, higher)| lower < higher);
    assert!(rising, "{added:?}");
    assert!(added[AMOUNTS.len() - 1] > most_at_full, "{added:?}");
}

/// A Clean amp's Amount keeps a held sine at its level, within a decibel, however far it is turned up.
#[test]
fn a_clean_amps_amount_holds_the_level() {
    let within = 1.0;
    let clean = held_sine(NONE);
    for amount in AMOUNTS {
        let level = level_against(&held_sine(amount), &clean);
        assert!(level.abs() < within, "Amount {amount}: {level:.2} dB");
    }
}

/// An exponential Response is heard on a slow attack: half a second into a two-second attack, the note stands more
/// than 12 dB under a linear Response's.
#[test]
fn an_exponential_response_is_heard_on_a_slow_attack() {
    let (at_seconds, window_seconds, least_dip) = (0.5, 0.05, -12.0);
    let seconds = at_seconds + window_seconds;
    let linear = through_clean(NONE, NONE, SLOW_ATTACK_MS, seconds);
    let exponential = through_clean(NONE, FULL, SLOW_ATTACK_MS, seconds);
    let window = (at_seconds * RATE) as usize..(seconds * RATE) as usize;
    let dip = level_against(&exponential[window.clone()], &linear[window]);
    assert!(dip < least_dip, "{dip:.1} dB");
}
