// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's presets as a set exports them: each plays within a decibel of the first preset of its mode, the
//! electric guitar's and the bass's each matched to their own plain sound.

use llamatron_synthesis::constants::spec::{MODE, OSCILLATORS};
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_tests::exported_sound::exported_preset;

/// How far a preset may play from the first of its mode, in decibels of integrated loudness.
const MOST_APART_DECIBELS: f64 = 1.0;

/// The Guitar's registry entry.
fn guitar() -> &'static OscillatorEntry {
    oscillators::REGISTRY.iter().find(|entry| entry.name == NAME).expect("the Guitar")
}

/// The mode a preset plays in, by its file word.
fn mode_of(preset: &SoundPreset) -> String {
    let data = preset.to_data();
    let mode = data.get(OSCILLATORS).and_then(|part| part.get(MODE)).and_then(|mode| mode.as_str());
    mode.expect("each Guitar preset names its mode").to_string()
}

/// How loud a preset plays the tests' tune and chord, in LUFS.
fn loudness_of(preset: &&'static SoundPreset) -> f64 {
    let (rate, samples) = exported_preset(guitar(), preset);
    integrated_loudness(&samples, rate)
}

#[test]
fn each_guitar_preset_plays_within_a_decibel_of_the_first_of_its_mode() {
    let presets: Vec<&'static SoundPreset> = guitar().presets.iter().collect();
    let loudness = map_on_threads(&presets, loudness_of);
    let mut failures = Vec::new();
    for (place, preset) in presets.iter().enumerate() {
        let first = presets.iter().position(|each| mode_of(each) == mode_of(preset));
        let first = first.expect("a preset is the first of its mode or follows it");
        let apart = loudness[place] - loudness[first];
        if apart.abs() > MOST_APART_DECIBELS {
            failures.push(format!(
                "{}: {apart:+.2} dB from {}",
                preset.name(),
                presets[first].name()
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
