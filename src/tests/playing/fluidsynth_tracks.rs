// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracks FluidSynth plays: an instrument whose Engine is Off plays nothing through the device it keeps, a copy of
//! a melodic track past its channels is refused, and an import gives FluidSynth as many melodic tracks as it has
//! channels for.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::import::MidiImport;
use llamatron_importers::writing::add_imported;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_midi::MELODIC_CHANNELS;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::FocusAfter;
use llamatron_model::commands::prompt::Answer;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::fluidsynth_tracks::fluidsynth_limit;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::song::clipboard::{
    ArrangeItem, ArrangePlace, CopiedPatterns, Taking, PASTE,
};
use llamatron_model::objects::track::Track;
use llamatron_session::constants::spec;
use llamatron_session::document::Document;
use llamatron_session::playback::realtime::transport::routes;
use llamatron_tests::{read_set, track_id};
const FULL_SET: &str = "playing/as_many_melodic_tracks_as_fluidsynth_plays.yml";
const SILENT_TRACK: &str = "silent melody";
const IMPORTED: &str = "imported song";

#[test]
fn an_instrument_switched_off_plays_nothing_through_the_device_it_keeps() {
    let document = Document::new(read_set(FULL_SET), None);
    let routes = routes(&document);
    assert!(!routes.is_empty());
    let silent = track_id(document.song(), SILENT_TRACK);
    assert!(routes.iter().all(|(track, _)| *track != silent));
}

/// A copy of a track pasted after it, as Arrange copies it: the Engine of the copy's instrument, or the refusal.
fn copied_engine(document: &mut Document, track: &str) -> Result<SoundEngine, Refused> {
    let seed = 7;
    let track = track_id(document.song(), track);
    let place = ArrangePlace::Track(track);
    let item =
        ArrangeItem::of(document.song(), place).expect("the track is copied to the clipboard");
    let mut request = Request::new(Target::Paste { item, taking: Taking::Copy, after: place });
    request.answers.push(Answer::Word(CopiedPatterns::Same.label()));
    let mut random = MersenneTwister::new(Seed::Whole(seed));
    let pasted = document.change_set_in(|scope| PASTE.apply(scope, &request, &mut random))?;
    let Some(FocusAfter::Track(copy)) = pasted.focus_after else {
        panic!("the cursor goes to the copy");
    };
    let instrument = document.song().track(copy).map(Track::own_instrument);
    Ok(instrument.expect("an instrument").get(&SOUND_ENGINE))
}

#[test]
fn a_copy_of_a_melodic_track_past_the_last_channel_is_refused_and_one_of_a_drum_track_is_not() {
    let mut document = Document::new(read_set(FULL_SET), None);
    let melodic_track = "melody 2";
    let drum_track = "kick drum";
    assert_eq!(copied_engine(&mut document, melodic_track), Err(fluidsynth_limit()));
    assert_eq!(copied_engine(&mut document, drum_track), Ok(SoundEngine::Fluidsynth));
}

#[test]
fn an_import_gives_each_track_an_instrument_and_fluidsynth_the_melodic_tracks_it_can_play() {
    let setlist = read_set(FULL_SET);
    let song = setlist.song(spec::SONG).expect("the song");
    let grid =
        SongRealizer::new(&setlist, song, Some(TEST_SEED)).render().expect("the song renders");
    let (_, bytes) =
        song_file(&grid, spec::SONG, SongFileKind::GeneralMidi).expect("the file writes");
    let import = MidiImport::new(&bytes).expect("the file reads back");
    let imported = import.imported(&setlist, &import.choices(IMPORTED));
    let silent_tracks = 1;
    assert_eq!(imported.song.silent, silent_tracks);
    let with_song = add_imported(&setlist, &imported.song).expect("the set takes the song");
    let song = with_song.song(IMPORTED).expect("the imported song");
    let mut melodic = 0;
    for track in song.tracks() {
        let name = track.name();
        let through_fluidsynth = track.own_instrument().uses_fluidsynth();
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
