// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The exports of a song with a track that plays through a plugin, the test synth in place of one installed: the WAV
//! export contains its sound, in time with the song whatever delay the plugin reports, and the Live set export is
//! refused.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::{Instrument, COMPONENT_STATE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::offline::render_song;
use llamatron_playback::plugins::find_plugins_in;
use llamatron_strings::errors;
use llamatron_test_plugins::{
    make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind, STARTING_LEVEL,
};
use llamatron_tests::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::settings;
use llamatron_tests::test_names;

/// The tune, and a delay a plugin may report, in samples, against none.
const TUNE: [i64; 4] = [1, 3, 5, 8];
const DELAY: u32 = 512;
const NO_DELAY: u32 = 0;
/// Louder than this, a sample is heard.
const HEARD: f64 = 1e-3;

/// A song whose one track plays the tune through the test synth, found as an installed plugin, which starts from a
/// state with a delay.
fn plugin_song(delay: u32) -> Setlist {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    find_plugins_in(vec![folder]);
    let made = settings(&[
        (FileLayout::NAME, Data::text(test_names::TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::PLUGIN)),
        (InstrumentWords::PLUGIN, Data::text(TestPluginKind::Synth.name())),
    ]);
    let mut instrument = Instrument::from_data(&made).expect("the plugin instrument is valid");
    instrument
        .set(&COMPONENT_STATE, Some(synth_state(delay, STARTING_LEVEL)))
        .expect("a state is bytes");
    song_of_pattern(pattern_of(&TUNE.map(Some), &[]), TrackType::Normal, instrument)
}

/// The place of the first sample heard in a song's WAV export.
fn first_heard(set: &Setlist) -> usize {
    let document = Document::new(set.clone(), None);
    let sound = render_song(&document, &rendered(set), TEST_SEED).expect("the song plays offline");
    let heard = sound.samples.iter().position(|sample| sample.abs() > HEARD);
    heard.expect("the plugin track is heard")
}

/// A WAV export of a song whose track plays through a plugin contains that track's sound, and a plugin that reports a
/// delay is heard from the same sample as one that reports none (3933 A).
#[test]
fn a_plugin_track_is_heard_in_the_wav_export_in_time_whatever_its_delay() {
    let in_time = first_heard(&plugin_song(NO_DELAY));
    assert_eq!(first_heard(&plugin_song(DELAY)), in_time, "the delay is made up for");
}

/// The Live set export of a song with a plugin track is refused, saying why.
#[test]
fn a_song_with_a_plugin_track_is_not_exported_as_a_live_set() {
    let document = Document::new(plugin_song(NO_DELAY), None);
    let folder = test_folder();
    let refused = ExportKind::LiveSet.write(&document, Path::new(&folder));
    let message = refused.expect_err("the Live set is refused").into_message();
    assert_eq!(message, errors::ERR_LIVE_SET_HAS_PLUGIN_TRACKS);
}
