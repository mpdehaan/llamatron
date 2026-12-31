// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers, as its set file holds them, reach the engine: each submixer's Volume, Character and effects, the
//! master's Volume, and every mixer the song leaves out a plain one; and so do the Mixer and the Pan of an instrument.

use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::engine_setup::{outside_sounds, routed_instruments};
use llamatron_playback::realtime::transport::routes;
use llamatron_playback::sound_spec::{mixers_spec, PluginBlocks};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::instrument_spec::{CENTER_PAN, RIGHTMOST_PAN};
use llamatron_synthesis::mixers::{MixerPlace, FIRST_SUBMIXER, SUBMIXERS};
use llamatron_synthesis::song_mixers::{OutsideSounds, SongMixers};
use llamatron_tests_sets::instruments::to_played;
use llamatron_tests_sets::{read_set, test_names, track_id};
use llamatron_tests_sound::sounds::{sent_spec, settings};
use llamatron_tests_sound::synth_playing::{sound, text, typed, whole, RATE};

/// The scenario's set: one instrument in the second submixer, which has a Character and a reverb, under a quieter
/// master.
const MIXERS_SET: &str = "playing/mixers_set.yml";
/// The scenario's set of two FluidSynth tracks: the lead chose the third submixer, the bass none.
const FLUIDSYNTH_SET: &str = "playing/fluidsynth_mixers.yml";
const CHOSEN: &str = test_names::LEAD;
const LEFT_ALONE: &str = test_names::BASS;

#[test]
fn an_instruments_mixer_and_pan_reach_the_engine() {
    let (last_mixer, hard_left) = (3, 0);
    let placed = |pairs: &[(&str, Data)]| {
        let mut instrument = settings(&[
            (FileLayout::NAME, text(test_names::TRIED)),
            (InstrumentWords::SOUND_ENGINE, text(SoundEngineWords::BUILT_IN)),
            (InstrumentWords::SOUND, sound(&[(spec::OSCILLATORS, typed(spec::BASIC))])),
        ]);
        for (key, value) in pairs {
            instrument.set(key, value.clone());
        }
        let held = Instrument::from_data(&instrument).expect("the instrument is valid");
        let spec = sent_spec(&to_played(&held));
        Patch::compiled(&spec, RATE).placing
    };
    let plain = placed(&[]);
    assert_eq!(plain.submixer, 0, "the first submixer by default");
    let middle = CENTER_PAN as f64 / RIGHTMOST_PAN as f64;
    assert_eq!(plain.pan, middle, "the middle by default");
    let moved = placed(&[(MIXER.name(), whole(last_mixer)), (PAN.name(), whole(hard_left))]);
    assert_eq!(moved.submixer, (last_mixer - 1) as usize);
    assert_eq!(moved.pan, 0.0);
}

/// A set saved and read again keeps its song's submixers and its master, each with its Volume, Character and effects.
#[test]
fn a_saved_set_keeps_its_songs_mixers() {
    let setlist = read_set(MIXERS_SET);
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let song = |setlist: &Setlist| setlist.song(SONG).cloned().expect("the song");
    let (before, after) = (song(&setlist), song(&read));
    assert!(before.own(&song::MIXERS).is_some(), "the scenario has submixers");
    assert!(before.own(&song::MASTER).is_some(), "the scenario has a master");
    assert_eq!(after.own(&song::MIXERS), before.own(&song::MIXERS), "the submixers");
    assert_eq!(after.own(&song::MASTER), before.own(&song::MASTER), "the master");
}

#[test]
fn a_songs_mixers_reach_the_engine_as_its_file_holds_them() {
    let setlist = read_set(MIXERS_SET);
    let song = setlist.song(SONG).expect("the song");
    let plugins = PluginBlocks { song: song.id(), playing: &[] };
    let sent = mixers_spec(song, &OutsideSounds::default(), plugins).expect("the mixers are sent");
    let mixers = SongMixers::from_data(&sent);
    let submixer = |index: usize| mixers.mixer(MixerPlace::Submixer(index));
    let (whole, second_volume, master_volume) = (1.0, 0.6, 0.8);
    assert_eq!(submixer(0).level(), whole);
    let second = submixer(1);
    assert_eq!(second.level(), second_volume);
    let character = second.character();
    assert_eq!(character.get(spec::TYPE).and_then(Data::as_str), Some(spec::TRANSISTOR));
    let playing = second.playing_blocks().into_iter().filter(|block| !block.is_null()).count();
    assert_eq!(playing, 1, "its effects");
    assert_eq!(submixer(SUBMIXERS - 1).level(), whole, "a mixer left out is plain");
    assert_eq!(mixers.mixer(MixerPlace::Master).level(), master_volume);
}

#[test]
fn each_fluidsynth_channel_plays_into_the_submixer_its_tracks_instrument_chose() {
    let document = Document::new(read_set(FLUIDSYNTH_SET), None);
    let routes = routes(&document);
    let song = document.song();
    let channel_of = |track: &str| {
        let track = track_id(song, track);
        let (_, route) = routes.iter().find(|(id, _)| *id == track).expect("the track's route");
        usize::try_from(route.channel).expect("a channel")
    };
    let plugins = PluginBlocks { song: song.id(), playing: &[] };
    let submixers = outside_sounds(&routed_instruments(&document, &routes), plugins).submixers;
    let (third, first) = (3, FIRST_SUBMIXER);
    assert_eq!(submixers[channel_of(CHOSEN)], third);
    assert_eq!(submixers[channel_of(LEFT_ALONE)], first);
    let listed = song.tracks_in_submixer(third, document.global().midi_devices());
    assert_eq!(listed, [track_id(song, CHOSEN)], "Plays lists it");
}
