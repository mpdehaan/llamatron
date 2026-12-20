// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The user's level match (1495 B): every engine at its defaults plays as loud as FluidSynth's General MIDI piano, and
//! every effect at its defaults keeps the level of what comes into it, each within 1 dB of K-weighted integrated
//! loudness, heard in the WAV export.

use std::f64::consts::TAU;

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry, Suitability};
use llamatron_tests::loudness::integrated_loudness;
use llamatron_tests::set_text;

use crate::playing::fluidsynth_wav::exported_set;

/// The sets: the piano's tune and chord then a Basic's, and a saw's chord then the same through Drive; what the test
/// writes over in them; each scene's seconds; and how far apart two loudnesses may be, in LU.
const ENGINES: &str = "playing/loudness_match.yml";
const EFFECTS: &str = "playing/loudness_effects.yml";
const ENGINE_TYPE: &str = "type: basic";
const TRACK_TYPE: &str = "track_type: normal";
/// The synth's clips, on its track 2 in the scenes 3 and 4, and the same clips playing the groove.
const SYNTH_TUNE: &str = "[3, 2, { patterns: [tune] }]";
const SYNTH_CHORD: &str = "[4, 2, { patterns: [chord] }]";
const SYNTH_GROOVES: (&str, &str) =
    ("[3, 2, { patterns: [groove] }]", "[4, 2, { patterns: [groove] }]");
const EFFECT: &str = "effect: drive";
const SCENE_SECONDS: f64 = 4.0;
const MOST_APART: f64 = 1.0;
const STEREO: usize = 2;

/// A set's text exported: the loudness of its first scenes and of the scenes after them, in LUFS, a scene count each.
fn loudness_before_and_after(text: &str, scenes: usize) -> (f64, f64) {
    let setlist = Setlist::read_text(text).expect("the set is valid");
    let (rate, samples) = exported_set(&setlist);
    let half = (SCENE_SECONDS * f64::from(rate)) as usize * STEREO * scenes;
    let end = (half * 2).min(samples.len());
    let rate = f64::from(rate);
    (integrated_loudness(&samples[..half], rate), integrated_loudness(&samples[half..end], rate))
}

/// How much louder an engine at its defaults plays the tune and the chord than the piano, in LU: a kit its groove.
fn engine_apart(entry: &OscillatorEntry) -> f64 {
    let kind = TrackType::ALL.iter().find(|kind| oscillators::is_taken(entry.name, kind.takes()));
    let (tune, chord) =
        if entry.range == Suitability::Kit { SYNTH_GROOVES } else { (SYNTH_TUNE, SYNTH_CHORD) };
    let kind = kind.expect("a track takes every type").word();
    let text = set_text(ENGINES)
        .replace(ENGINE_TYPE, &format!("type: {}", entry.name))
        .replace(TRACK_TYPE, &format!("track_type: {kind}"))
        .replace(SYNTH_TUNE, tune)
        .replace(SYNTH_CHORD, chord);
    let scenes = 2;
    let (piano, engine) = loudness_before_and_after(&text, scenes);
    engine - piano
}

/// How much louder a saw's chord comes out of an effect at its defaults than it goes in, in LU.
fn effect_apart(name: &str) -> f64 {
    let text = set_text(EFFECTS).replace(EFFECT, &format!("effect: {name}"));
    let (dry, wet) = loudness_before_and_after(&text, 1);
    wet - dry
}

/// Every engine at its defaults plays the tune and the chord as loud as the General MIDI piano, a kit a groove, and
/// every effect at its defaults leaves a saw's chord as loud as it came in, each within 1 LU. Before the match, by the
/// same measure, the SID played 5.5 LU over the piano and Asheville 4.9 under; Drive took 3.8 LU off and Rotary 3.6.
#[test]
fn every_engine_plays_as_loud_as_the_piano_and_every_effect_keeps_its_level() {
    let mut apart: Vec<(&str, f64)> =
        effects::REGISTRY.iter().map(|entry| (entry.name, effect_apart(entry.name))).collect();
    if fluidsynth_installed() {
        apart.extend(oscillators::REGISTRY.iter().map(|entry| (entry.name, engine_apart(entry))));
    } else {
        eprintln!(
            "FluidSynth is not installed here, so the engines cannot be heard against its piano"
        );
    }
    let far: Vec<&(&str, f64)> = apart.iter().filter(|(_, lu)| lu.abs() > MOST_APART).collect();
    assert!(far.is_empty(), "{far:?} of {apart:?}");
}

/// Every circuit of the Chorus at its defaults leaves a saw's chord as loud as it came in, within 1 LU, as the effect
/// at its defaults does with its first.
#[test]
fn every_chorus_circuit_keeps_its_level() {
    let chorus = effects::chorus::constants::NAME;
    let apart: Vec<(&str, f64)> = effects::chorus::constants::CIRCUITS
        .iter()
        .map(|circuit| {
            let block = format!("{chorus}, {}: {circuit}", effects::chorus::constants::CIRCUIT);
            (*circuit, effect_apart(&block))
        })
        .collect();
    let far: Vec<&(&str, f64)> = apart.iter().filter(|(_, lu)| lu.abs() > MOST_APART).collect();
    assert!(far.is_empty(), "{far:?} of {apart:?}");
}

/// The loudness meter reads a 997 Hz sine at -20 dB of full scale in both channels as -20 LUFS, as the standard's own
/// check does, at the export's rate and at 48 kHz.
#[test]
fn the_loudness_meter_reads_a_sine_as_the_standard_does() {
    let (hertz, seconds, decibels) = (997.0, 5.0, -20.0);
    let (decibel_base, amplitude_decade) = (10f64, 20.0);
    let level = decibel_base.powf(decibels / amplitude_decade);
    let export_rate = 44100.0;
    let standard_rate = 48000.0;
    for rate in [export_rate, standard_rate] {
        let samples: Vec<f64> = (0..(seconds * rate) as usize)
            .flat_map(|place| {
                let sample = level * (TAU * hertz * place as f64 / rate).sin();
                [sample, sample]
            })
            .collect();
        let near = 0.05;
        let read = integrated_loudness(&samples, rate);
        assert!((read - decibels).abs() < near, "{rate}: {read}");
    }
}
