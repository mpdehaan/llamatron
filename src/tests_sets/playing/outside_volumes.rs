// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Volume on the Output tab of every engine whose sound is made outside the built-in synth, a FluidSynth sound and a
//! plugin, sets the level the track is heard at in the WAV export, as a share of the sound's full level: at half the
//! Volume the track is half as loud.

use llamatron_core::data::Data;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{fluidsynth_installed, render_song, SongToRender};
#[cfg(target_os = "macos")]
use llamatron_playback::plugins::find_plugins_in;
use llamatron_synthesis::constants::spec::{PLUGIN, VOLUME};
use llamatron_synthesis::synth::sound::settings::FULL_VOLUME;
#[cfg(target_os = "macos")]
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};
use llamatron_tests_sets::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests_sets::test_names;
use llamatron_tests_sound::sounds::settings;

/// The tune, and the two Volumes the track is heard at, in percent.
const TUNE: [i64; 4] = [1, 3, 5, 8];
const FULL: i64 = FULL_VOLUME;
const HALF: i64 = FULL_VOLUME / 2;
/// How near the ratio of the two levels must be to the ratio of the two Volumes.
const NEAR: f64 = 1e-6;

/// A song whose one track plays the tune on an engine, its instrument's other settings as given, its sound at a
/// Volume.
fn song_on(engine: &str, more: &[(&str, Data)], volume: i64) -> Setlist {
    let mut pairs = vec![
        (FileLayout::NAME, Data::text(test_names::TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(engine)),
        (InstrumentWords::SOUND, settings(&[(VOLUME, Data::whole(volume))])),
    ];
    pairs.extend(more.iter().cloned());
    let instrument = Instrument::from_data(&settings(&pairs)).expect("the instrument is valid");
    song_of_pattern(pattern_of(&TUNE.map(Some), &[]), TrackType::Normal, instrument)
}

/// The loudest sample of a song's WAV export.
fn loudest(set: &Setlist) -> f64 {
    let document = Document::new(set.clone(), None);
    let sound = render_song(
        &SongToRender::new(&document, &rendered(set), TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song plays offline");
    sound.samples.iter().map(|sample| sample.abs()).fold(0.0, f64::max)
}

/// A track on an engine, its other settings as given, heard in the WAV export, and at half the Volume half as loud.
fn assert_half_volume_is_half_as_loud(engine: &str, more: &[(&str, Data)]) {
    let full = loudest(&song_on(engine, more, FULL));
    assert!(full > 0.0, "{engine}: the track is heard");
    let half = loudest(&song_on(engine, more, HALF));
    let ratio = half / full;
    let wanted = HALF as f64 / FULL as f64;
    assert!((ratio - wanted).abs() < NEAR, "{engine}: {half} against {full}");
}

/// A FluidSynth track at half the Volume is half as loud in the WAV export.
#[test]
fn a_fluidsynth_tracks_volume_sets_its_level_in_the_wav_export() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    assert_half_volume_is_half_as_loud(SoundEngineWords::FLUIDSYNTH, &[]);
}

/// A plugin track, the test synth found as an installed plugin, at half the Volume is half as loud in the WAV export.
#[cfg(target_os = "macos")]
#[test]
fn a_plugin_tracks_volume_sets_its_level_in_the_wav_export() {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    find_plugins_in(vec![folder]);
    let plugin = [(PLUGIN, Data::text(TestPluginKind::Synth.name()))];
    assert_half_volume_is_half_as_loud(SoundEngineWords::PLUGIN, &plugin);
}
