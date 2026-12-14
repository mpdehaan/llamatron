// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export plays a FluidSynth track as playing the song does: through the submixer its instrument chose and the
//! effects on its own FX tab, so that a darkening effect in either makes the exported file darker.

use std::path::PathBuf;

use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_session::constants::spec;
use llamatron_session::document::Document;
use llamatron_session::playback::wav::{export, fluidsynth_installed, read_wave};
use llamatron_tests::read_set;
/// The scenario's sets: a FluidSynth flute playing a tune into a plain submixer, the same into a submixer that darkens
/// it, and the same with a darkening effect on its own FX tab.
const PLAIN: &str = "playing/fluidsynth_wav_plain.yml";
const DARK_MIXER: &str = "playing/fluidsynth_wav_dark_mixer.yml";
const OWN_EFFECT: &str = "playing/fluidsynth_wav_own_effect.yml";
/// How much less bright a tilt of 6 dB down at least leaves the flute, as a share of the plain flute's brightness.
const DARKER_BY: f64 = 0.9;
/// A set where FluidSynth's piano plays a tune and then a new built-in synth plays it; each scene's seconds; and how
/// far apart in loudness the two may be, in decibels.
const LEVEL_MATCH: &str = "playing/level_match.yml";
const SCENE_SECONDS: f64 = 4.0;
const MOST_APART_DECIBELS: f64 = 3.0;

/// A set's song exported to a WAV file and read back: its rate, and its samples from -1 to 1, two to a frame.
fn exported(set: &str) -> (u32, Vec<f64>) {
    let setlist = read_set(set);
    let song = setlist.song(spec::SONG).expect("the song");
    let grid =
        SongRealizer::new(&setlist, song, Some(TEST_SEED)).render().expect("the song renders");
    let document = Document::new(setlist.clone(), None);
    let file_name = set.replace('/', "_").replace(".yml", ".wav");
    let path: PathBuf = std::env::temp_dir().join(format!("{}_{file_name}", std::process::id()));
    export(&document, &grid, &path).expect("the WAV export");
    let read = read_wave(&path).expect("the WAV file reads back");
    let _ = std::fs::remove_file(&path);
    read
}

/// How bright a sound is: the power of its changes from one sample to the next, as a share of its own power.
fn brightness(samples: &[f64]) -> f64 {
    let neighbors = 2;
    let power: f64 = samples.iter().map(|sample| sample * sample).sum();
    let changes: f64 =
        samples.windows(neighbors).map(|pair| (pair[1] - pair[0]) * (pair[1] - pair[0])).sum();
    changes / power
}

#[test]
fn a_fluidsynth_track_plays_through_its_submixer_and_its_own_effects_in_the_wav_export() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    let (_, plain) = exported(PLAIN);
    assert!(plain.iter().any(|sample| *sample != 0.0), "the flute is heard");
    let plain_brightness = brightness(&plain);
    for (set, through) in [(DARK_MIXER, "its submixer"), (OWN_EFFECT, "its own effect")] {
        let darkened = brightness(&exported(set).1);
        assert!(
            darkened < plain_brightness * DARKER_BY,
            "darkened by {through}: {darkened} against {plain_brightness}"
        );
    }
}

/// A new built-in synth plays at about the loudness of FluidSynth's General MIDI piano: the same tune, one after the
/// other in one export, within 3 dB by the root of their mean squares. Before the level match the synth was 18 dB louder.
#[test]
fn a_new_built_in_synth_plays_about_as_loud_as_the_general_midi_piano() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its loudness cannot be heard");
        return;
    }
    let (rate, samples) = exported(LEVEL_MATCH);
    let stereo = 2;
    let scene = (SCENE_SECONDS * f64::from(rate)) as usize * stereo;
    let loudness = |part: &[f64]| {
        let power = part.iter().map(|sample| sample * sample).sum::<f64>() / part.len() as f64;
        let decibels_a_power_decade = 10.0;
        decibels_a_power_decade * power.log10()
    };
    let (piano, synth) = (loudness(&samples[..scene]), loudness(&samples[scene..scene * stereo]));
    assert!(
        (synth - piano).abs() < MOST_APART_DECIBELS,
        "the synth {synth:.1} dB, the piano {piano:.1} dB"
    );
}
