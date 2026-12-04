// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers, as its set file holds them, reach the engine: each submixer's Volume, Character and effects, the
//! master's Volume, and every mixer the song leaves out a plain one.

use llamatron_backend::mixers::SUBMIXERS;
use llamatron_model::file::data::Data;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::limits::FIRST_SUBMIXER;
use llamatron_names::file_format::SongSetting;
use llamatron_names::{scenario, spec};
use llamatron_tests::read_set;
use llamatron_tracker::document::Document;
use llamatron_tracker::playback::realtime::transport::{fluid_submixers, routes};
use llamatron_tracker::playback::sound_spec::mixers_spec;

/// The scenario's set: one instrument in the second submixer, which has a Character and a reverb, under a quieter
/// master.
const MIXERS_SET: &str = "playing/mixers_set.yml";
/// The scenario's set of two FluidSynth tracks: the lead chose the third submixer, the bass none.
const FLUIDSYNTH_SET: &str = "playing/fluidsynth_mixers.yml";
const CHOSEN: &str = scenario::LEAD;
const LEFT_ALONE: &str = scenario::BASS;

fn number(value: Option<&Data>) -> f64 {
    value.and_then(Data::as_f64).unwrap_or(f64::NAN)
}

/// A set saved and read again keeps its song's submixers and its master, each with its Volume, Character and effects.
#[test]
fn a_saved_set_keeps_its_songs_mixers() {
    let setlist = read_set(MIXERS_SET);
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let song = |setlist: &Setlist, setting: &str| {
        setlist
            .song(spec::SONG)
            .and_then(|song| song.stored_value(setting).cloned())
    };
    for setting in [SongSetting::MIXERS, SongSetting::MASTER] {
        assert!(
            song(&setlist, setting).is_some(),
            "the scenario has {setting}"
        );
        assert_eq!(song(&read, setting), song(&setlist, setting), "{setting}");
    }
}

#[test]
fn a_songs_mixers_reach_the_engine_as_its_file_holds_them() {
    let setlist = read_set(MIXERS_SET);
    let song = setlist.song(spec::SONG).expect("the song");
    let no_fluid_channels = [];
    let mixers = mixers_spec(song, &no_fluid_channels);
    let submixers = mixers
        .get(spec::MIXERS)
        .and_then(Data::as_list)
        .expect("the submixers");
    assert_eq!(submixers.len(), SUBMIXERS);
    let (whole, second_volume, master_volume) = (1.0, 0.6, 0.8);
    assert_eq!(number(submixers[0].get(spec::VOLUME)), whole);
    let second = &submixers[1];
    assert_eq!(number(second.get(spec::VOLUME)), second_volume);
    let character = second.get(spec::CHARACTER).expect("a Character");
    assert_eq!(
        character.get(spec::TYPE).and_then(Data::as_str),
        Some(spec::TRANSISTOR)
    );
    let effects = second
        .get(spec::EFFECTS)
        .and_then(Data::as_list)
        .expect("its effects");
    assert_eq!(effects.len(), 1);
    let last = &submixers[SUBMIXERS - 1];
    assert_eq!(
        number(last.get(spec::VOLUME)),
        whole,
        "a mixer left out is plain"
    );
    let master = mixers.get(spec::MASTER).expect("the master");
    assert_eq!(number(master.get(spec::VOLUME)), master_volume);
}

#[test]
fn each_fluidsynth_channel_plays_into_the_submixer_its_tracks_instrument_chose() {
    let document = Document::new(read_set(FLUIDSYNTH_SET), None);
    let routes = routes(&document);
    let channel_of = |track: &str| {
        let (_, route) = routes
            .iter()
            .find(|(name, _)| name == track)
            .expect("the track's route");
        usize::try_from(route.channel).expect("a channel")
    };
    let song = document.song();
    let submixers = fluid_submixers(song, &routes);
    let (third, first) = (3, FIRST_SUBMIXER);
    assert_eq!(submixers[channel_of(CHOSEN)], third);
    assert_eq!(submixers[channel_of(LEFT_ALONE)], first);
    assert_eq!(song.tracks_in_submixer(third), [CHOSEN], "Plays lists it");
}
