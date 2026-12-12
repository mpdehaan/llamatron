// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's own behavior beyond one setting: its genre and subgenre are stored together, a subgenre kept only where
//! it belongs to the genre, and a rename or a track taken out is followed through every name the song's settings hold.

use super::*;
use crate::objects::setlist::Setlist;
use crate::schema::tables::constants::genres;

/// The tempo of the made-up song.
const BEATS: i64 = 120;

/// The made-up song's track, and the name it is renamed to.
mod test_names {
    pub(super) const LEAD: &str = "lead";
    pub(super) const PIANO: &str = "piano";
    pub(super) const BASS: &str = "bass";
}
use test_names::{BASS, LEAD, PIANO};

#[test]
fn a_subgenre_that_does_not_fit_its_genre_is_dropped() {
    let mut song = Song::at_tempo(BEATS).expect("a song takes the tempo");
    song.set_genre(Some(genres::ROCK));
    song.set_subgenre(Some(genres::PUNK));
    assert_eq!(song.own(&SUBGENRE).as_deref(), Some(genres::PUNK));
    song.set_genre(Some(genres::POP));
    assert_eq!(song.own(&GENRE).as_deref(), Some(genres::POP));
    assert_eq!(song.own(&SUBGENRE), None);
    song.set_subgenre(Some(genres::PUNK));
    assert_eq!(song.own(&SUBGENRE), None);
}

#[test]
fn a_genre_written_as_a_mashup_is_read_as_the_mashup_genre_and_its_subgenre() {
    let written = format!("{}{MASHUP_SUFFIX}", genres::ROCK.to_lowercase());
    let data = Data::map_of(vec![(GENRE.name(), Data::text(&written))]);
    let set = Setlist::empty().expect("an empty set");
    let song = Song::from_data(&data, &set).expect("a song of a genre reads");
    assert_eq!(song.own(&GENRE).as_deref(), Some(MASHUP));
    assert_eq!(song.own(&SUBGENRE).as_deref(), Some(genres::ROCK));
}

#[test]
fn a_renamed_track_is_followed_by_the_preview_instrument_and_a_track_taken_out_forgotten() {
    let mut song = Song::at_tempo(BEATS).expect("a song takes the tempo");
    let lead = NewTrack { name: LEAD, place: None, kind: TrackType::Normal };
    song.add_track(&lead, Instrument::off());
    assert!(song.set(&PREVIEW_INSTRUMENT, Some(LEAD.to_string())).is_ok());
    assert!(song.rename_track(LEAD, PIANO).is_ok());
    assert_eq!(song.own(&PREVIEW_INSTRUMENT).as_deref(), Some(PIANO));
    song.remove_track(PIANO);
    assert_eq!(song.own(&PREVIEW_INSTRUMENT), None);
}

/// A song of normal tracks by name, each playing an instrument.
fn song_of(tracks: &[(&str, Instrument)]) -> Song {
    let mut song = Song::at_tempo(BEATS).expect("a song takes the tempo");
    for (name, instrument) in tracks {
        let track = NewTrack { name, place: None, kind: TrackType::Normal };
        song.add_track(&track, instrument.clone());
    }
    song
}

/// Chooses an engine for a track's instrument through the song.
fn choose(song: &mut Song, track: &str, engine: SoundEngine) -> Result<(), String> {
    song.change_instrument(track, |instrument| instrument.set(&SOUND_ENGINE, Some(engine)))
}

/// An engine chosen again finds its own settings as they were: the MIDI device and the track used from stay while
/// another engine plays the instrument.
#[test]
fn an_engines_own_settings_stay_while_another_engine_plays() {
    let port = "a port";
    let midi = Instrument::through_port(port, 1).expect("a channel MIDI has");
    let sampled = Instrument::general_midi(Some(1)).expect("the piano");
    let mut song = song_of(&[(LEAD, sampled.clone()), (BASS, sampled), (PIANO, midi)]);
    for engine in [SoundEngine::Synth, SoundEngine::Midi] {
        assert!(choose(&mut song, PIANO, engine).is_ok());
    }
    let piano = song.track_instrument(PIANO).expect("the piano's instrument");
    assert_eq!(piano.played_device().as_deref(), Some(port));
    assert!(choose(&mut song, PIANO, SoundEngine::OtherTrack).is_ok());
    assert_eq!(song.instrument_owner(PIANO).as_deref(), Some(LEAD), "the first that may be used");
    let to_bass =
        song.change_instrument(PIANO, |instrument| instrument.set(&TRACK, Some(BASS.to_string())));
    assert!(to_bass.is_ok());
    for engine in [SoundEngine::Off, SoundEngine::OtherTrack] {
        assert!(choose(&mut song, PIANO, engine).is_ok());
    }
    assert_eq!(song.instrument_owner(PIANO).as_deref(), Some(BASS));
}

/// Use from other track is refused where no other track has an instrument of its own, and where another track uses
/// this one's; the instrument is left as it was.
#[test]
fn use_from_other_track_is_refused_with_nothing_to_use_or_while_used() {
    let mut alone = song_of(&[(LEAD, Instrument::general_midi(Some(1)).expect("the piano"))]);
    let refused = choose(&mut alone, LEAD, SoundEngine::OtherTrack);
    assert_eq!(refused, Err(errors::ERR_NO_OTHER_INSTRUMENT.to_string()));
    let lead = alone.track_instrument(LEAD).expect("the lead's instrument");
    assert_eq!(lead.get(&SOUND_ENGINE), SoundEngine::Fluidsynth);
    let mut used = song_of(&[
        (LEAD, Instrument::general_midi(Some(1)).expect("the piano")),
        (PIANO, Instrument::through_track(LEAD)),
    ]);
    let refused = choose(&mut used, LEAD, SoundEngine::OtherTrack);
    let user = named(errors::ERR_INSTRUMENT_USED_BY_TRACK, &[(fill::NAME, PIANO.into())]);
    assert_eq!(refused, Err(user));
}

/// FluidSynth is refused for a melodic track when every one of its channels is taken.
#[test]
fn fluidsynth_is_refused_with_no_channel_free() {
    let names: Vec<String> =
        (0..=MOST_FLUIDSYNTH_TRACKS).map(|number| format!("{LEAD} {number}")).collect();
    let mut tracks: Vec<(&str, Instrument)> = names
        .iter()
        .map(|name| (name.as_str(), Instrument::general_midi(Some(1)).expect("the piano")))
        .collect();
    tracks.push((PIANO, Instrument::off()));
    let mut song = song_of(&tracks);
    let refused = choose(&mut song, PIANO, SoundEngine::Fluidsynth);
    let full =
        named(errors::ERR_FLUIDSYNTH_TRACKS_FULL, &[(fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())]);
    assert_eq!(refused, Err(full));
}
