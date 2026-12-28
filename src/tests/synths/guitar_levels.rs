// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting of the Guitar that changes its tone does not change how loud it is: its pickups, Tone, Pick position,
//! Hardness, strings, body and tuning, each heard in the presets' own tune against the first sound of its mode; and a
//! fretless, whose notes fall faster, is a little softer there.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS_STRINGS, BASS_TUNING, BODY, BRIDGE, FINGERS, FRETLESS, HARDNESS, MWAH, NAME, NECK,
    PICKUPS, PICKUP_TYPE, PICK_POSITION, PLAYED_WITH, STRINGS, TONE, TUNING,
};
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry};
use llamatron_synthesis::synth::sound::{editor, SynthSound};
use llamatron_tests::exported_sound::exported_sound;
use llamatron_tests::sounds::{moved, shown_rows};

use super::guitar_balance::FRETLESS_PLUCKED;
use super::guitar_plucks::{preset_sound, BASS_FINGERSTYLE, PICKED};
use super::testing::{text, whole};

/// How far a sound may be from the first of its mode, in decibels of integrated loudness.
const MOST_APART_DECIBELS: f64 = 1.5;
/// How much louder than it a fretless is, whose notes start as loud and fall faster, in decibels.
const FRETLESS_LOUDER: RangeInclusive<f64> = -3.0..=0.5;
/// The values of Tone, of Mwah, of Pick position and of Hardness that are heard.
const TONES: [i128; 5] = [0, 20, 50, 70, 100];
const MWAHS: [i128; 3] = [0, 35, 100];
const PICK_POSITIONS: [i128; 3] = [45, 90, 150];
const HARDNESSES: [i128; 2] = [0, 100];

/// Some settings of a sound's oscillators, by their file keys.
pub(crate) type Changes = Vec<(&'static str, Data)>;

/// Every value that a setting offers on the first sound of its mode.
pub(crate) fn every_value(first: &str, setting: &'static str) -> Vec<Changes> {
    let oscillators = preset_sound(first, &[]).get(OSCILLATORS).expect("its oscillators").clone();
    let editor = editor(OSCILLATORS, NAME).expect("the Guitar's settings");
    let row = shown_rows(&editor, &oscillators)
        .into_iter()
        .find(|row| row.facts.setting == Some(setting))
        .expect("the mode shows the setting");
    let values = moved(&row.facts).into_iter().filter_map(|value| value.into_data());
    values.map(|value| vec![(setting, value)]).collect()
}

/// Each change of a list with each of another.
pub(crate) fn each_with_each(some: &[Changes], others: &[Changes]) -> Vec<Changes> {
    some.iter()
        .flat_map(|one| others.iter().map(move |other| [&one[..], &other[..]].concat()))
        .collect()
}

/// A setting at each of some numbers.
pub(crate) fn numbers(setting: &'static str, values: &[i128]) -> Vec<Changes> {
    values.iter().map(|value| vec![(setting, whole(*value))]).collect()
}

/// How loud the first sound of a mode plays the presets' tune with some of its settings changed, in LUFS.
fn loudness(first: &str, changes: &Changes) -> f64 {
    let entry: &OscillatorEntry =
        oscillators::REGISTRY.iter().find(|entry| entry.name == NAME).expect("the Guitar");
    let sound = SynthSound::from_data(&preset_sound(first, changes));
    let (rate, samples) = exported_sound(entry, &sound);
    integrated_loudness(&samples, rate)
}

/// Assert that the first sound of a mode is as loud after each of some changes as before it, showing each that is not.
fn assert_as_loud(first: &str, changes: &[Changes]) {
    assert_louder_by(first, changes, &(-MOST_APART_DECIBELS..=MOST_APART_DECIBELS));
}

/// Assert that the first sound of a mode is within some decibels over itself after each of some changes, showing each
/// that is not.
fn assert_louder_by(first: &str, changes: &[Changes], bounds: &RangeInclusive<f64>) {
    let before = loudness(first, &Vec::new());
    let apart = map_on_threads(changes, |change| loudness(first, change) - before);
    let failures: Vec<String> = changes
        .iter()
        .zip(&apart)
        .filter(|(_, apart)| !bounds.contains(apart))
        .map(|(change, apart)| format!("{change:?}: {apart:+.2} dB"))
        .collect();
    let (count, all) = (failures.len(), changes.len());
    assert!(failures.is_empty(), "{count} of {all}: {failures:#?}");
}

#[test]
fn every_pickup_of_every_type_is_as_loud_at_every_tone() {
    let pickups = each_with_each(&every_value(PICKED, PICKUPS), &every_value(PICKED, PICKUP_TYPE));
    assert_as_loud(PICKED, &each_with_each(&pickups, &numbers(TONE, &TONES)));
}

#[test]
fn a_string_picked_nearer_the_bridge_or_the_neck_is_as_loud() {
    let pickups = [NECK, BRIDGE].map(|pickup| vec![(PICKUPS, text(pickup))]);
    assert_as_loud(PICKED, &each_with_each(&numbers(PICK_POSITION, &PICK_POSITIONS), &pickups));
}

#[test]
fn every_hardness_set_of_strings_body_and_tuning_and_fingers_are_as_loud_on_a_guitar() {
    let changes = [
        numbers(HARDNESS, &HARDNESSES),
        every_value(PICKED, STRINGS),
        every_value(PICKED, BODY),
        every_value(PICKED, TUNING),
        vec![vec![(PLAYED_WITH, text(FINGERS))]],
    ];
    assert_as_loud(PICKED, &changes.concat());
}

#[test]
fn every_set_of_strings_and_tuning_are_as_loud_on_a_bass() {
    let strings = every_value(BASS_FINGERSTYLE, BASS_STRINGS);
    let tunings = every_value(BASS_FINGERSTYLE, BASS_TUNING);
    assert_as_loud(BASS_FINGERSTYLE, &[strings, tunings].concat());
}

#[test]
fn a_fretless_is_a_little_softer_on_a_tune_as_its_notes_fall_faster() {
    let plucked = (PICK_POSITION, whole(FRETLESS_PLUCKED));
    let fretless =
        MWAHS.map(|mwah| vec![plucked.clone(), (FRETLESS, Data::Bool(true)), (MWAH, whole(mwah))]);
    assert_louder_by(BASS_FINGERSTYLE, &fretless, &FRETLESS_LOUDER);
}
