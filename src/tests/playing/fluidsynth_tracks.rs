// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracks FluidSynth plays: an instrument whose Engine is Off plays nothing through the device it keeps, and an
//! import gives FluidSynth as many melodic tracks as it has channels for.

use llamatron_engine::realizer::SongRealizer;
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::import::{ImportChoices, MidiImport};
use llamatron_importers::writing::add_imported;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Track;
use llamatron_names::file_format::{InstrumentKind, Section};
use llamatron_names::midi::MELODIC_CHANNELS;
use llamatron_names::spec;
use llamatron_tests::read_set;
use llamatron_tracker::document::Document;
use llamatron_tracker::playback::realtime::transport::routes;

const SEED: i64 = 7;
const FULL_SET: &str = "playing/as_many_melodic_tracks_as_fluidsynth_plays.yml";
const SILENT_TRACK: &str = "silent melody";
const IMPORTED: &str = "imported song";

#[test]
fn an_instrument_switched_off_plays_nothing_through_the_device_it_keeps() {
    let document = Document::new(read_set(FULL_SET), None);
    let routes = routes(&document, &[]);
    assert!(!routes.is_empty());
    assert!(routes.iter().all(|(track, _)| track != SILENT_TRACK));
}

/// The kind of the instrument of a copy of a track, copied as Arrange copies it.
fn copied_kind(document: &mut Document, track: &str) -> String {
    let copy = document
        .copy_named(Section::TRACKS, track)
        .expect("the copy");
    document.silence_past_fluidsynth(&copy);
    let held = document.song().track(&copy).and_then(Track::own_instrument);
    held.expect("an instrument").kind().to_string()
}

#[test]
fn a_copy_of_a_melodic_track_past_the_last_channel_is_off_and_one_of_a_drum_track_is_not() {
    let mut document = Document::new(read_set(FULL_SET), None);
    let melodic_track = "melody 2";
    let drum_track = "kick drum";
    assert_eq!(
        copied_kind(&mut document, melodic_track),
        InstrumentKind::OFF
    );
    assert_eq!(copied_kind(&mut document, drum_track), InstrumentKind::MIDI);
}

#[test]
fn an_import_gives_each_track_an_instrument_and_fluidsynth_the_melodic_tracks_it_can_play() {
    let setlist = read_set(FULL_SET);
    let song = setlist.song(spec::SONG).expect("the song");
    let grid = SongRealizer::new(&setlist, song, Some(SEED))
        .render()
        .expect("the song renders");
    let (_, bytes) =
        song_file(&grid, spec::SONG, SongFileKind::GeneralMidi).expect("the file writes");
    let import = MidiImport::new(&bytes).expect("the file reads back");
    let imported = import.imported(&setlist, &ImportChoices::named(IMPORTED));
    let silent_tracks = 1;
    assert_eq!(imported.song.silent, silent_tracks);
    let with_song = add_imported(&setlist, &imported.song).expect("the set takes the song");
    let song = with_song.song(IMPORTED).expect("the imported song");
    let mut melodic = 0;
    for (name, track) in song.tracks() {
        assert!(track.own_instrument().is_some(), "{name}");
        let through_fluidsynth = track
            .own_instrument()
            .is_some_and(Instrument::uses_fluidsynth);
        if track.is_drum() {
            assert!(through_fluidsynth, "{name}");
            continue;
        }
        melodic += 1;
        let has_a_channel = melodic <= MELODIC_CHANNELS.len();
        assert_eq!(through_fluidsynth, has_a_channel, "{name}");
    }
    assert!(melodic > MELODIC_CHANNELS.len());
}
