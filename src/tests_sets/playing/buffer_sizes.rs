// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song played live at each size of the sound card's buffer: whatever its tracks play through, a built-in synth,
//! FluidSynth, a plugin synth, plugin effects or a MIDI device, its notes are sent as much earlier as each way is later,
//! so that every track is heard at the same moment.

use std::time::{Duration, Instant};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::add_device_of_port;
use llamatron_document::Document;
use llamatron_midi::NOTE_ON;
use llamatron_model::objects::global::audio_output::{ChosenOutput, BUFFER_SIZES};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::launches::Playback;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_playback::plugins::find_plugins_in;
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_synthesis::constants::spec::EFFECTS;
use llamatron_synthesis::instrument_spec::MIXER;
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};
use llamatron_tests_sets::scenarios::{add_playing_track, pattern_of, song_of_pattern};
use llamatron_tests_sound::sounds::{list, settings};

use super::plugin_effects::{built_in_through, test_effect};
use super::plugin_tracks::test_synth;

/// The delay that some of the plugins report, in samples, and the level the test effect plays at.
const DELAY: i64 = 512;
const NO_DELAY: i64 = 0;
const LEVEL: f32 = 1.0;
/// The submixer with a plugin effect and one with none, counted from 1, and the first's place among the mixers.
const THROUGH_AN_EFFECT: i64 = 2;
const PLAIN: i64 = 1;
const EFFECT_PLACE: MixerPlace = MixerPlace::Submixer(1);
/// The plugins that a sound passes through: the main mixer's, and one more of its own.
const AND_ITS_OWN: i64 = 2;
/// The rate that a silent run's sound plays at, in samples a second.
const RATE: f64 = 48_000.0;
/// The MIDI device's port.
const DEVICE: &str = "a device";
/// The tune's steps, and its two notes' places among them, further from each other than notes are sent ahead.
const STEPS: usize = 6;
const FIRST_NOTE: usize = 1;
const LAST_NOTE: usize = 5;
/// How long the plugins may take to load and the notes to be sent, and how often what plays is planned ahead.
const SENT_WITHIN: Duration = Duration::from_secs(20);
const TICK: Duration = Duration::from_millis(5);

/// A track of the test's song: its name, its instrument, how many plugins the sound passes through one after another on
/// its way out, and how many samples late those report to be.
struct PlayedTrack {
    name: &'static str,
    instrument: Instrument,
    plugins: i64,
    delay: i64,
}

/// A track for each thing that a track can play through. The main mixer has a plugin effect, which every sound but the
/// MIDI device's passes through.
fn played_tracks() -> Vec<PlayedTrack> {
    let effect = |delay: i64| test_effect(delay as u32, LEVEL, None);
    let track = |name, instrument, plugins, delay| PlayedTrack { name, instrument, plugins, delay };
    let through_device = Instrument::through_midi_device(DEVICE);
    let mut tracks = vec![
        track("through a device", through_device, 0, NO_DELAY),
        track("built in", built_in_through(vec![], PLAIN), 1, NO_DELAY),
        track("own effect", built_in_through(vec![effect(DELAY)], PLAIN), AND_ITS_OWN, DELAY),
        track("submixer's effect", built_in_through(vec![], THROUGH_AN_EFFECT), AND_ITS_OWN, DELAY),
        track("plugin synth", test_synth(DELAY as u32, None), AND_ITS_OWN, DELAY),
    ];
    if fluidsynth_installed() {
        let mut sampled = Instrument::general_midi(None).expect("a drum kit");
        sampled.set(&MIXER, Some(PLAIN)).expect("a submixer");
        tracks.push(track("sampled sounds", sampled, 1, NO_DELAY));
    }
    tracks
}

/// A document of a song in which every track plays the same note at the same moment, and the tracks' ids.
fn document_playing(tracks: &[PlayedTrack]) -> (Document, Vec<TrackId>) {
    let tune = || {
        let mut degrees = vec![None; STEPS];
        degrees[FIRST_NOTE] = Some(1);
        degrees[LAST_NOTE] = Some(1);
        pattern_of(&degrees, &[])
    };
    let lead = built_in_through(vec![], PLAIN);
    let mut set = song_of_pattern(tune(), TrackType::Normal, lead);
    let add = |track: &PlayedTrack| {
        let id = add_playing_track(&mut set, track.name, tune());
        let key = InstrumentOwner { song: SONG, track: id }.key();
        let change = |instrument: &mut Instrument| {
            *instrument = track.instrument.clone();
            Ok(())
        };
        set.change_instrument(&key, change).expect("the track's instrument");
        id
    };
    let ids = tracks.iter().map(add).collect();
    let song = set.song_mut(SONG).expect("the song");
    for (place, delay) in [(EFFECT_PLACE, DELAY), (MixerPlace::Master, NO_DELAY)] {
        let blocks = list(vec![test_effect(delay as u32, LEVEL, None)]);
        let sound = SynthSound::from_data(&settings(&[(EFFECTS, blocks)]));
        song.set_mixer(place, &song.mixer(place).with_sound(&sound));
    }
    let mut document = Document::new(set, None);
    add_device_of_port(&mut document, DEVICE);
    (document, ids)
}

/// The test's song played live and in silence: its tracks with their ids, and what plays it.
struct PlayedSong {
    tracks: Vec<PlayedTrack>,
    ids: Vec<TrackId>,
    document: Document,
    playback: Playback,
}

impl PlayedSong {
    fn new() -> PlayedSong {
        connect_test_ports(&[DEVICE]);
        let tracks = played_tracks();
        let (document, ids) = document_playing(&tracks);
        let folder = test_folder();
        make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
        make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
        find_plugins_in(vec![folder]);
        PlayedSong { tracks, ids, document, playback: Playback::default() }
    }

    /// Choose a size of Buffer, and play the song from its start.
    fn play_at(&mut self, size: i64) {
        let chosen = ChosenOutput { buffer: size, ..ChosenOutput::first_pair_of(None) };
        self.playback.play_through_output(chosen);
        self.play();
    }

    fn play(&mut self) {
        self.playback.play_from_scene(&self.document, 0).expect("the song plays");
    }

    /// When a note of each track, by its place among the track's notes, is sent, in seconds, once all of them are.
    fn sent_notes(&mut self, place: usize) -> Vec<f64> {
        let began = Instant::now();
        loop {
            self.playback.tick(&self.document);
            let sent = self.playback.transport().sent_events();
            let note_of = |track: &TrackId| {
                let own = sent.iter().filter(|event| event.tag.track == *track);
                let is_note =
                    |event: &&TimelineEvent| event.kind == i64::from(NOTE_ON) && event.value > 0;
                own.filter(is_note).nth(place).map(|event| event.seconds)
            };
            if let Some(notes) = self.ids.iter().map(note_of).collect() {
                return notes;
            }
            assert!(began.elapsed() < SENT_WITHIN, "every track's note is sent");
            std::thread::sleep(TICK);
        }
    }

    /// Check that a note of each track, by its place, is sent earlier than the MIDI device's by a buffer once for each
    /// plugin its sound passes through, and by the delays that those report.
    fn check_in_time(&mut self, place: usize, buffer: i64) {
        let sent = self.sent_notes(place);
        for (track, seconds) in self.tracks.iter().zip(&sent) {
            let early = ((sent[0] - seconds) * RATE).round() as i64;
            let expected = track.plugins * buffer + track.delay;
            assert_eq!(early, expected, "{} at {buffer}, note {place}", track.name);
        }
    }
}

/// At each size of Buffer every track's note is sent as much earlier as its way out is later, so that all of them are
/// heard at once, from the first play on.
#[test]
fn every_track_is_in_time_at_every_size_of_the_buffer() {
    let mut song = PlayedSong::new();
    for size in BUFFER_SIZES {
        song.play_at(size);
        song.check_in_time(0, size);
        song.playback.stop();
    }
}

/// Where the sound card comes to ask for more samples at once than Buffer says while the song plays, as another program
/// makes it, the notes still to come are in time at that size, and the next play goes back to Buffer's once the sound
/// card asks for no more than that again.
#[test]
fn every_track_stays_in_time_where_the_sound_card_comes_to_ask_for_longer_chunks() {
    let (chosen, asked) = (128, 512);
    let mut song = PlayedSong::new();
    song.play_at(chosen);
    song.check_in_time(0, chosen);
    song.playback.transport().ask_for_chunk(asked as usize);
    song.check_in_time(1, asked);
    song.playback.stop();
    song.play();
    song.check_in_time(0, chosen);
}
