// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The user's level match (1495 B): every engine at its defaults plays as loud as FluidSynth's General MIDI piano, and
//! every effect at its defaults keeps the level of what comes into it, each within 1 dB of K-weighted integrated
//! loudness, heard in the WAV export.

use std::f64::consts::TAU;

use llamatron_model::file::constants::file_format::InstrumentWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::effects::{self, MadeFor};
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry};
use llamatron_synthesis::synth::sound::settings::FULL_VOLUME;
use llamatron_tests_sets::exported_sound::{
    engine_set_text, exported_halves, ENGINES, PIANO_SCENES,
};
use llamatron_tests_sets::{set_text, with_replaced};

/// The set of a saw's chord then the same through Drive, and that of a guitar's strummed chords; what the test writes
/// over in them; and how far apart two loudnesses may be, in LU.
const EFFECTS: &str = "playing/loudness_effects.yml";
const GUITAR_EFFECTS: &str = "playing/loudness_guitar_effects.yml";
const EFFECT: &str = "effect: drive";
const MOST_APART: f64 = 1.0;
/// The piano's sound, after which the test writes its Volume.
const PIANO_SOUND: &str = "gm_sound: 0";
/// How many scenes a saw plays before it plays through an effect.
const DRY_SCENES: usize = 1;

/// A set's text exported: the loudness of its first scenes and of the scenes after them, in LUFS, a scene count each.
fn loudness_before_and_after(text: &str, scenes: usize) -> (f64, f64) {
    let setlist = Setlist::read_text(text).expect("the set is valid");
    let (rate, [before, after]) = exported_halves(&setlist, scenes);
    (integrated_loudness(&before, rate), integrated_loudness(&after, rate))
}

/// How loud the piano plays the tune and the chord, in LUFS, at the Volume of its full level: the engines were matched
/// to the piano as FluidSynth makes it, before the piano had a Volume of its own, whose default plays it quieter.
fn piano_loudness() -> f64 {
    let sound = InstrumentWords::SOUND;
    let full = format!("{PIANO_SOUND}, {sound}: {{ {}: {FULL_VOLUME} }}", spec::VOLUME);
    let text = with_replaced(set_text(ENGINES), &[(PIANO_SOUND, &full)]);
    loudness_before_and_after(&text, PIANO_SCENES).0
}

/// How loud an engine at its defaults plays the tune and the chord, in LUFS: a kit its groove.
fn engine_loudness(entry: &OscillatorEntry) -> f64 {
    loudness_before_and_after(&engine_set_text(entry), PIANO_SCENES).1
}

/// How much louder a saw's chord, or the chords of the instrument that an effect is made for, come out of the effect at
/// its defaults than they go in, in LU.
fn effect_apart(name: &str, made_for: Option<MadeFor>) -> f64 {
    let set = match made_for {
        Some(MadeFor::GuitarChords) => GUITAR_EFFECTS,
        None => EFFECTS,
    };
    let text = with_replaced(set_text(set), &[(EFFECT, &format!("effect: {name}"))]);
    let (dry, wet) = loudness_before_and_after(&text, DRY_SCENES);
    wet - dry
}

/// Every engine at its defaults plays the tune and the chord as loud as the General MIDI piano, a kit a groove, and
/// every effect at its defaults leaves what it is made for as loud as it came in, a saw's chord or a guitar's chords,
/// each within 1 LU. Before the match, by the same measure, the SID played 5.5 LU over the piano and Asheville 4.9
/// under; Drive took 3.8 LU off and Rotary 3.6. The piano is measured once, and the exports of the engines and of the
/// effects are shared among threads.
#[test]
fn every_engine_plays_as_loud_as_the_piano_and_every_effect_keeps_its_level() {
    let mut apart: Vec<(&str, f64)> = map_on_threads(effects::REGISTRY, |entry| {
        (entry.name, effect_apart(entry.name, entry.made_for))
    });
    if fluidsynth_installed() {
        let piano = piano_loudness();
        let engine_apart = |entry: &OscillatorEntry| (entry.name, engine_loudness(entry) - piano);
        apart.extend(map_on_threads(oscillators::REGISTRY, engine_apart));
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
            (*circuit, effect_apart(&block, None))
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
