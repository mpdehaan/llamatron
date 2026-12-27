// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound and exports of a song with a track that plays through a plugin, the test synth in place of one installed:
//! the WAV export contains its sound, in time with the song whatever delay the plugin reports, through the effects of
//! FX 1 to FX 4 and into the submixer its Output chose; and the Live set export is refused.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, COMPONENT_STATE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::engine_setup::{outside_sounds, routed_instruments};
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_playback::plugins::find_plugins_in;
use llamatron_playback::realtime::transport::routes;
use llamatron_playback::sound_spec::PluginBlocks;
use llamatron_strings::errors;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, MIX, PLUGIN};
use llamatron_synthesis::effects::multitap;
use llamatron_synthesis::instrument_spec::MIXER;
#[cfg(target_arch = "aarch64")]
use llamatron_test_plugins::make_intel_bundle;
use llamatron_test_plugins::{
    make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind, STARTING_LEVEL,
};
use llamatron_tests::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{list, settings};
use llamatron_tests::test_names;

/// The tune, and a delay a plugin may report, in samples, against none.
const TUNE: [i64; 4] = [1, 3, 5, 8];
const DELAY: u32 = 512;
const NO_DELAY: u32 = 0;
/// Louder than this, a sample is heard.
const HEARD: f64 = 1e-3;

/// A song whose one track plays the tune through the test synth, found as an installed plugin, which starts from a
/// state with a delay.
pub(super) fn plugin_song(delay: u32) -> Setlist {
    song_through_plugin(delay, None)
}

/// A song whose one track plays the tune through the test synth from a state with a delay, its instrument's sound
/// with these effects where it is given some.
fn song_through_plugin(delay: u32, effects: Option<Vec<Data>>) -> Setlist {
    let instrument = test_synth(delay, effects);
    song_of_pattern(pattern_of(&TUNE.map(Some), &[]), TrackType::Normal, instrument)
}

/// An instrument that plays the test synth, found as an installed plugin, from a state with a delay, its sound with
/// these effects where it is given some.
pub(super) fn test_synth(delay: u32, effects: Option<Vec<Data>>) -> Instrument {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    find_plugins_in(vec![folder]);
    let mut pairs = vec![
        (FileLayout::NAME, Data::text(test_names::TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::PLUGIN)),
        (PLUGIN, Data::text(TestPluginKind::Synth.name())),
    ];
    pairs.extend(
        effects.map(|blocks| (InstrumentWords::SOUND, settings(&[(EFFECTS, list(blocks))]))),
    );
    let made = settings(&pairs);
    let mut instrument = Instrument::from_data(&made).expect("the plugin instrument is valid");
    instrument
        .set(&COMPONENT_STATE, Some(synth_state(delay, STARTING_LEVEL).into()))
        .expect("a state is bytes");
    instrument
}

/// A song's WAV export's samples.
fn exported(set: &Setlist) -> Vec<f64> {
    let document = Document::new(set.clone(), None);
    let sound = render_song(
        &SongToRender::new(&document, &rendered(set), TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song plays offline");
    sound.samples
}

/// The place of the first sample heard in a song's WAV export.
fn first_heard(set: &Setlist) -> usize {
    let heard = exported(set).iter().position(|sample| sample.abs() > HEARD);
    heard.expect("the plugin track is heard")
}

/// An effect slot holding echoes at full Mix.
fn echoes_at_full_mix() -> Data {
    let full_mix = 100;
    settings(&[(EFFECT, Data::text(multitap::constants::NAME)), (MIX, Data::Whole(full_mix))])
}

/// FX 1 follows a plugin as it follows every sound: echoes at full Mix there are heard in the WAV export (the user's
/// acceptance of effects after a plugin).
#[test]
fn an_effect_in_fx_1_after_a_plugin_is_heard_in_the_wav_export() {
    let plain = exported(&plugin_song(NO_DELAY));
    let echoed = exported(&song_through_plugin(NO_DELAY, Some(vec![echoes_at_full_mix()])));
    assert_ne!(plain, echoed, "the echoes change what is heard");
}

/// A plugin track's Output chooses its submixer, 1 to 4, as every instrument's does (4002 A).
#[test]
fn a_plugin_tracks_output_plays_into_the_submixer_it_chose() {
    let chosen = 3;
    let mut set = plugin_song(NO_DELAY);
    let key = {
        let song = set.song_names()[0].to_string();
        let track = set.song(&song).expect("the song").track_ids()[0];
        InstrumentOwner { song: &song, track }.key()
    };
    let routed = |instrument: &mut Instrument| instrument.set(&MIXER, Some(chosen));
    set.change_instrument(&key, routed).expect("Mixer 3 is taken");
    let document = Document::new(set, None);
    let plugins = PluginBlocks { song: document.song().id(), playing: &[] };
    let routed = routed_instruments(&document, &routes(&document));
    let submixers = outside_sounds(&routed, plugins).submixers;
    assert!(submixers.contains(&chosen), "{submixers:?}");
}

/// A WAV export of a song whose track plays through a plugin contains that track's sound, and a plugin that reports a
/// delay is heard from the same sample as one that reports none (3933 A).
#[test]
fn a_plugin_track_is_heard_in_the_wav_export_in_time_whatever_its_delay() {
    let in_time = first_heard(&plugin_song(NO_DELAY));
    assert_eq!(first_heard(&plugin_song(DELAY)), in_time, "the delay is made up for");
}

/// The WAV export of a song through a plugin built for Intel alone sounds as that of the same plugin built for Apple
/// Silicon: every note, the plugin's state and its delay cross between the two programs, whose processors differ.
#[cfg(target_arch = "aarch64")]
#[test]
fn a_plugin_built_for_intel_is_heard_in_the_wav_export_as_one_built_for_apple_silicon() {
    let set = plugin_song(DELAY);
    let expected = exported(&set);
    let folder = test_folder();
    make_intel_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    find_plugins_in(vec![folder]);
    let heard = exported(&set);
    assert_eq!(heard.len(), expected.len());
    let is_alike = |(one, other): (&f64, &f64)| (one - other).abs() < HEARD;
    assert!(heard.iter().zip(&expected).all(is_alike), "the two exports sound alike");
    assert!(heard.iter().any(|sample| sample.abs() > HEARD), "the track is heard");
}

/// The Live set export of a song with a plugin track is refused, saying why.
#[test]
fn a_song_with_a_plugin_track_is_not_exported_as_a_live_set() {
    let document = Document::new(plugin_song(NO_DELAY), None);
    let folder = test_folder();
    let refused =
        ExportKind::LiveSet.write(&document, Path::new(&folder), &ExportProgress::default());
    let message = refused.expect_err("the Live set is refused").into_message();
    assert_eq!(message, errors::ERR_LIVE_SET_HAS_PLUGIN_TRACKS);
}
