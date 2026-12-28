// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's own behavior beyond one setting: its genre and subgenre are stored together, a subgenre kept only where
//! it belongs to the genre, and a rename or a track taken out is followed through every name the song's settings hold.

use super::*;
use crate::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use crate::objects::midi_devices::settings::MIDI_DEVICE;
use crate::objects::setlist::Setlist;
use crate::objects::song::constants::genres;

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
fn a_renamed_track_stays_the_preview_instrument_and_a_track_taken_out_is_forgotten() {
    let mut song = song_of(&[(LEAD, Instrument::off())]);
    let lead = id(&song, LEAD);
    assert!(song.set(&PREVIEW_INSTRUMENT, Some(lead)).is_ok());
    song.track_mut(lead).expect("the lead").put(&track::NAME, Some(PIANO.to_string()));
    assert_eq!(song.own(&PREVIEW_INSTRUMENT), Some(lead));
    assert_eq!(song.track_name(lead), PIANO);
    song.remove_track(lead);
    assert_eq!(song.own(&PREVIEW_INSTRUMENT), None);
}

#[test]
fn tracks_sharing_a_name_show_by_their_place_among_those_sharing_it_and_a_new_one_takes_the_lowest_free_id(
) {
    let off = Instrument::off;
    let mut song = song_of(&[(BASS, off()), (LEAD, off()), (BASS, off())]);
    let shown: Vec<String> =
        song.track_ids().into_iter().map(|track| song.track_name(track)).collect();
    let sharing = |place: usize| {
        named(names::MSG_DISPLAY_NAME, &[(fill::NAME, BASS.into()), (fill::NUMBER, place.into())])
    };
    let first = 1;
    let second = 2;
    assert_eq!(shown, [sharing(first), LEAD.to_string(), sharing(second)]);
    let lead = id(&song, LEAD);
    song.remove_track(lead);
    let added =
        song.add_track(&NewTrack { name: PIANO, place: None, kind: TrackType::Normal }, off());
    assert_eq!(added, lead, "the id the lead left free");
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

/// The id of the song's track a person sees by a name.
fn id(song: &Song, name: &str) -> TrackId {
    let ids = song.track_ids();
    ids.into_iter().find(|id| song.track_name(*id) == name).expect("a track of the name")
}

/// Chooses an engine for a track's instrument, by the track's name, through the song; the refusal's text.
fn choose(song: &mut Song, track: &str, engine: SoundEngine) -> Result<(), String> {
    let track = id(song, track);
    song.change_instrument(track, |instrument| instrument.set(&SOUND_ENGINE, Some(engine)))
        .map_err(ValueError::into_message)
}

/// An engine chosen again finds its own settings as they were: the MIDI device and the track used from stay while
/// another engine plays the instrument.
#[test]
fn an_engines_own_settings_stay_while_another_engine_plays() {
    let device = "Bass synth";
    let midi = Instrument::through_midi_device(device);
    let sampled = Instrument::general_midi(Some(1)).expect("the piano");
    let mut song = song_of(&[(LEAD, sampled.clone()), (BASS, sampled), (PIANO, midi)]);
    for engine in [SoundEngine::Synth, SoundEngine::Midi] {
        assert!(choose(&mut song, PIANO, engine).is_ok());
    }
    let (lead, bass, piano) = (id(&song, LEAD), id(&song, BASS), id(&song, PIANO));
    let played = song.track_instrument(piano).expect("the piano's instrument");
    assert_eq!(played.played_device().as_deref(), Some(device));
    assert!(choose(&mut song, PIANO, SoundEngine::OtherTrack).is_ok());
    assert_eq!(song.instrument_owner(piano), Some(lead), "the first that may be used");
    let to_bass = song.change_instrument(piano, |instrument| instrument.set(&TRACK, Some(bass)));
    assert!(to_bass.is_ok());
    for engine in [SoundEngine::Off, SoundEngine::OtherTrack] {
        assert!(choose(&mut song, PIANO, engine).is_ok());
    }
    assert_eq!(song.instrument_owner(piano), Some(bass));
}

/// An instrument on an engine with nothing chosen for it.
fn on_engine(engine: SoundEngine) -> Instrument {
    let mut instrument = Instrument::off();
    instrument.set(&SOUND_ENGINE, Some(engine)).expect("every engine is taken");
    instrument
}

/// An instrument that plays through a MIDI port chosen on its track, with no device chosen.
fn on_own_port() -> Instrument {
    let mut instrument = on_engine(SoundEngine::Midi);
    let port = Some("a port".to_string());
    let changed =
        instrument.change_device(&MidiDevices::default(), |device| device.set(&MIDI_DEVICE, port));
    changed.expect("a port is taken");
    instrument
}

/// An instrument that plays through a plugin synth.
fn on_plugin() -> Instrument {
    let (name, class) = ("Test Synth", "0123456789ABCDEF0123456789ABCDEF");
    let mut instrument = Instrument::off();
    instrument.use_plugin(name, class).expect("the plugin is taken");
    instrument
}

/// A song plays where a track of it plays through an instrument that can make sound: a built-in synth, FluidSynth, a
/// MIDI device or a plugin synth (4811 A).
#[test]
fn a_song_plays_through_every_engine_that_can_make_sound() {
    let cases = [
        ("Off", Instrument::off(), false),
        ("the built-in synth", on_engine(SoundEngine::Synth), true),
        ("FluidSynth", on_engine(SoundEngine::Fluidsynth), true),
        ("MIDI with no device", on_engine(SoundEngine::Midi), false),
        ("MIDI with a device", Instrument::through_midi_device("Bass synth"), true),
        ("MIDI with a port of the track's own and no device", on_own_port(), true),
        ("Plugin with no plugin", on_engine(SoundEngine::Plugin), false),
        ("Plugin with a plugin synth", on_plugin(), true),
    ];
    for (case, instrument, plays) in cases {
        let song = song_of(&[(LEAD, Instrument::off()), (BASS, instrument)]);
        assert_eq!(song.plays_in_real_time(), plays, "{case}");
    }
}

/// Use from other track is refused where no other track has an instrument of its own, and where another track uses
/// this one's; the instrument is left as it was.
#[test]
fn use_from_other_track_is_refused_with_nothing_to_use_or_while_used() {
    let mut alone = song_of(&[(LEAD, Instrument::general_midi(Some(1)).expect("the piano"))]);
    let refused = choose(&mut alone, LEAD, SoundEngine::OtherTrack);
    assert_eq!(refused, Err(errors::ERR_NO_OTHER_INSTRUMENT.to_string()));
    let lead = alone.track_instrument(id(&alone, LEAD)).expect("the lead's instrument");
    assert_eq!(lead.get(&SOUND_ENGINE), SoundEngine::Fluidsynth);
    let lead = TrackId::first_free(std::iter::empty());
    let mut used = song_of(&[
        (LEAD, Instrument::general_midi(Some(1)).expect("the piano")),
        (PIANO, Instrument::through_track(lead)),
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
    assert_eq!(refused, Err(fluidsynth_limit_text()));
}
