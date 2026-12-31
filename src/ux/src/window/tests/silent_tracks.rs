// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person is told of tracks that cannot sound: a set opened with tracks that cannot play says so in one dialog,
//! a line for FluidSynth and one for each MIDI device that is not set up or not connected, each with its own count
//! (3693, 3695, 3696 A); and a WAV export in which a track would be silent fails in a dialog that counts them (3692,
//! 3694).
//!
//! Tests list no MIDI port of the computer, so every device set up is not connected; whether FluidSynth is installed
//! is set for each test, which runs in a process of its own, by the environment variables that say where it is.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionRequest;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::testing::fixtures::{self, add_device_of_port};
use llamatron_document::testing::test_names::{NOWHERE, OTHER};
use llamatron_document::Document;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_model::objects::track::{Track, MUTE};
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::{
    ERR_CANT_EXPORT_TITLE, ERR_CANT_PLAY_TITLE, ERR_NO_FLUIDSYNTH_TRACKS,
};

use super::choose;
use super::exporting::{empty_folder, export_into, files_in};
use super::listening::play_through_device;
use super::set_page::saved_path;
use crate::testing::constants::{NEW_SONG, TEST_SET};
use crate::testing::UiDescriptionReader;
use crate::window::UiWindow;

/// The variables FluidSynth is found by: what switches it off, and where its library and its SoundFont are.
const NO_FLUIDSYNTH: &str = "NO_FLUIDSYNTH";
const FLUIDSYNTH_PLACES: [&str; 2] = ["LLAMATRON_FLUIDSYNTH_LIBRARY", "LLAMATRON_SOUNDFONT"];

/// The set files these tests save and open.
const SILENT_SET: &str = "silent_tracks.yml";
const ONE_SILENT_SET: &str = "one_silent_track.yml";
const PLAYING_SET: &str = "playing_tracks.yml";
/// The folders the WAV exports go to.
mod test_names {
    pub(super) const ONE_SILENT_FOLDER: &str = "one_silent";
    pub(super) const TWO_SILENT_FOLDER: &str = "two_silent";
    pub(super) const NOTHING_LOST_FOLDER: &str = "nothing_lost";
    pub(super) const NO_SOUND_FOLDER: &str = "no_sound";
    pub(super) const NO_CLIPS_FOLDER: &str = "no_clips";
}
use test_names::{
    NOTHING_LOST_FOLDER, NO_CLIPS_FOLDER, NO_SOUND_FOLDER, ONE_SILENT_FOLDER, TWO_SILENT_FOLDER,
};

/// How many tracks play through FluidSynth where a test has more than one.
const SEVERAL: usize = 2;

/// Whether the computer has FluidSynth, as a test has it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum UiFluidsynthPresence {
    Installed,
    Missing,
}

/// The rest of the test run as on a computer that has FluidSynth, or has not: any file stands for its library and its
/// SoundFont, since nothing here plays through them.
pub(super) fn use_computer_with(fluidsynth: UiFluidsynthPresence) {
    let is_off = u8::from(fluidsynth == UiFluidsynthPresence::Missing);
    std::env::set_var(NO_FLUIDSYNTH, is_off.to_string());
    for place in FLUIDSYNTH_PLACES {
        std::env::set_var(place, TEST_SET);
    }
}

/// A track's instrument of the current song changed.
pub(super) fn change_instrument(
    document: &mut Document,
    track: TrackId,
    change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
) {
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    document.change_set(|set| {
        set.change_instrument(&key, change).expect("the instrument changes");
    });
}

/// A track's instrument given an engine.
fn give_engine(document: &mut Document, track: TrackId, engine: SoundEngine) {
    change_instrument(document, track, |held| held.set(&SOUND_ENGINE, Some(engine)));
}

/// The current song's tracks.
pub(super) fn tracks(document: &Document) -> Vec<TrackId> {
    document.song().tracks().iter().map(Track::id).collect()
}

/// The tests' set, so many of its song's first tracks playing through FluidSynth.
fn set_with_on_fluidsynth(count: usize) -> Document {
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    for track in tracks(&document).into_iter().take(count) {
        give_engine(&mut document, track, SoundEngine::Fluidsynth);
    }
    document
}

/// The tests' set, its song's first track playing through an external MIDI device.
pub(super) fn set_playing_through(device: &str) -> Document {
    let mut document = set_with_on_fluidsynth(0);
    play_first_track_through(&mut document, device);
    document
}

/// The current song's first track made to play through an external MIDI device of its port's name.
pub(super) fn play_first_track_through(document: &mut Document, device: &str) {
    add_device_of_port(document, device);
    let first = *tracks(document).first().expect("the song has a track");
    change_instrument(document, first, |held| play_through_device(held, device));
}

/// The tests' set, two tracks playing through FluidSynth and one through each of two devices.
fn set_of_silent_tracks() -> Document {
    let mut document = set_with_on_fluidsynth(SEVERAL);
    for (track, device) in tracks(&document).into_iter().skip(SEVERAL).zip([NOWHERE, OTHER]) {
        change_instrument(&mut document, track, |held| play_through_device(held, device));
    }
    document
}

/// The current song copied, so that the set has two songs of the same tracks.
pub(super) fn copy_song(document: &mut Document) {
    let name = document.current_song_name().to_string();
    document.change_set(|set| {
        let copy = ListActionRequest::Copy { name: &name, new: NEW_SONG };
        set.perform(SetSectionWords::SONGS, copy).expect("the song is copied");
    });
}

/// A set saved to a file of its own.
fn saved(mut document: Document, file: &str) -> PathBuf {
    let path = saved_path(file);
    document.save(&path).expect("the set saves");
    path
}

/// A set file opened through Open, in the window on a new set.
fn open(path: &Path) -> UiDescriptionReader {
    open_in(UiWindow::on_set(None).expect("a new set opens"), path)
}

/// A set file opened through Open in a window.
fn open_in(window: UiWindow, path: &Path) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    reader.send(choose(Command::Open));
    reader.choose_path(path);
    assert_eq!(reader.window().session.document.path(), Some(path), "the set is open");
    reader
}

/// The dialog open says each line under a title, and ENTER on its OK closes it.
pub(super) fn assert_told(reader: &mut UiDescriptionReader, title: &str, lines: &[&str]) {
    assert_eq!(reader.subwindow_title(), Some(title));
    assert_eq!(reader.subwindow_rows(), lines);
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "OK closes the dialog");
}

#[test]
fn a_song_plays_unless_one_of_its_own_devices_is_not_connected() {
    let connected = "Brass Rack";
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let first_song = document.current_song_name().to_string();
    connect_test_ports(&[connected]);
    play_first_track_through(&mut document, connected);
    copy_song(&mut document);
    document.select_song(NEW_SONG);
    play_first_track_through(&mut document, NOWHERE);
    document.select_song(&first_song);
    let mut window = UiWindow::new(SetSession::new(document));
    window.perform(choose(Command::Play));
    assert!(window.is_playing(), "the first song's device is connected");
    window.perform(choose(Command::Stop));
    window.turn_to_song(NEW_SONG);
    let mut reader = UiDescriptionReader::of(window);
    reader.send(choose(Command::Play));
    assert!(!reader.window().is_playing(), "the second song's device is not");
    let told = reader.subwindow_rows().join(" ");
    assert!(told.contains(NOWHERE), "{told}");
}

/// A set opened whose tracks cannot play says so once: the tracks of all its songs counted, FluidSynth's in one line
/// and each device's in a line of its own; as the program starts on it, and as Open opens it.
#[test]
fn opening_a_set_whose_tracks_cannot_play_says_how_many_for_each_reason() {
    use_computer_with(UiFluidsynthPresence::Missing);
    let mut document = set_of_silent_tracks();
    copy_song(&mut document);
    let path = saved(document, SILENT_SET);
    let lines = [
        "4 tracks cannot play: FluidSynth is not installed",
        "2 tracks cannot play: MIDI device (nowhere) is not set up",
        "2 tracks cannot play: MIDI device (other) is not set up",
    ];
    let started = UiWindow::on_set(Some(&path)).expect("the set opens");
    for mut reader in [UiDescriptionReader::of(started), open(&path)] {
        assert_told(&mut reader, ERR_CANT_PLAY_TITLE, &lines);
    }
}

/// One track is told of as one track, a device that is set up but not connected apart from one that is not set up, and
/// FluidSynth where it is installed is not told of.
#[test]
fn opening_a_set_with_one_track_that_cannot_play_says_one_track() {
    let path = saved(set_of_silent_tracks(), ONE_SILENT_SET);
    use_computer_with(UiFluidsynthPresence::Installed);
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    add_device_of_port(&mut window.session.document, OTHER);
    let devices = [
        "1 track cannot play: MIDI device (nowhere) is not set up",
        "1 track cannot play: MIDI device (other) is not connected",
    ];
    assert_told(&mut open_in(window, &path), ERR_CANT_PLAY_TITLE, &devices);
    use_computer_with(UiFluidsynthPresence::Missing);
    let path = saved(set_with_on_fluidsynth(1), ONE_SILENT_SET);
    let line = "1 track cannot play: FluidSynth is not installed";
    assert_told(&mut open(&path), ERR_CANT_PLAY_TITLE, &[line]);
}

/// A set whose every track can play opens with no dialog: built-in synths on a computer without FluidSynth, and
/// FluidSynth where it is installed.
#[test]
fn opening_a_set_whose_tracks_can_all_play_says_nothing() {
    for (fluidsynth, count) in
        [(UiFluidsynthPresence::Missing, 0), (UiFluidsynthPresence::Installed, SEVERAL)]
    {
        use_computer_with(fluidsynth);
        let path = saved(set_with_on_fluidsynth(count), PLAYING_SET);
        assert!(!open(&path).is_subwindow_open(), "{count} tracks play through FluidSynth");
    }
}

/// A set exported as WAV on a computer without FluidSynth, and the folder it goes to.
fn export_without_fluidsynth(document: Document, way: &str) -> (UiDescriptionReader, PathBuf) {
    export_on_computer_with(UiFluidsynthPresence::Missing, document, way)
}

/// A set exported as WAV on a computer that has FluidSynth, or has not, and the folder it goes to.
fn export_on_computer_with(
    fluidsynth: UiFluidsynthPresence,
    document: Document,
    way: &str,
) -> (UiDescriptionReader, PathBuf) {
    use_computer_with(fluidsynth);
    let folder = empty_folder(way, ExportKind::Wav);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    export_into(&mut reader, ExportKind::Wav, &folder);
    (reader, folder)
}

/// A WAV export in which tracks would be silent fails, saying how many, and writes nothing.
#[test]
fn a_wav_export_with_tracks_that_would_be_silent_fails_saying_how_many() {
    let cases = [
        (1, ONE_SILENT_FOLDER, "1 track cannot be exported: FluidSynth is not installed"),
        (SEVERAL, TWO_SILENT_FOLDER, "2 tracks cannot be exported: FluidSynth is not installed"),
    ];
    for (count, way, line) in cases {
        let document = set_with_on_fluidsynth(count);
        let (mut reader, folder) = export_without_fluidsynth(document, way);
        assert_told(&mut reader, ERR_CANT_EXPORT_TITLE, &[line]);
        assert!(files_in(&folder).is_empty(), "nothing is written");
    }
}

/// Why a track plays nothing in the song.
#[derive(Clone, Copy, PartialEq, Eq)]
enum UiQuietReason {
    Muted,
    NoClips,
}

/// The short song with a second track through FluidSynth, a copy of the first that plays nothing.
fn short_song_with_quiet_track(reason: UiQuietReason) -> Document {
    let mut document = fixtures::empty_set();
    let song = document.current_song_name().to_string();
    let first = tracks(&document)[0];
    let mut second = None;
    document.change_set(|set| {
        let held = set.song_mut(&song).expect("the current song");
        let copied = held.copy_track(first, OTHER).expect("the track is copied");
        if reason == UiQuietReason::NoClips {
            for scene in 0..held.scenes().len() {
                held.take_clip(scene, copied);
            }
        }
        let track = held.track_mut(copied).expect("the copied track");
        let is_muted = reason == UiQuietReason::Muted;
        track.set(&MUTE, Some(is_muted)).expect("the track takes Mute");
        second = Some(copied);
    });
    give_engine(&mut document, second.expect("a second track"), SoundEngine::Fluidsynth);
    document
}

/// A FluidSynth track that plays nothing in the song, muted or with no clips, stops no WAV export.
#[test]
fn a_wav_export_is_written_where_only_tracks_that_play_nothing_need_fluidsynth() {
    for reason in [UiQuietReason::Muted, UiQuietReason::NoClips] {
        let document = short_song_with_quiet_track(reason);
        let (reader, folder) = export_without_fluidsynth(document, NOTHING_LOST_FOLDER);
        assert!(!reader.is_subwindow_open(), "{:?}", reader.subwindow_rows());
        assert_eq!(files_in(&folder).len(), 1, "the WAV file is written");
    }
}

/// A WAV export of a song whose every clip plays a MIDI device is refused, though another track, which has no clips,
/// plays through FluidSynth, installed or not, or through a built-in synth.
#[test]
fn a_wav_export_whose_only_track_with_a_sound_has_no_clips_is_refused() {
    let cases = [
        (UiFluidsynthPresence::Missing, SoundEngine::Fluidsynth),
        (UiFluidsynthPresence::Installed, SoundEngine::Fluidsynth),
        (UiFluidsynthPresence::Missing, SoundEngine::Synth),
    ];
    for (fluidsynth, engine) in cases {
        let mut document = short_song_with_quiet_track(UiQuietReason::NoClips);
        for (track, device) in tracks(&document).into_iter().zip([NOWHERE, OTHER]) {
            change_instrument(&mut document, track, |held| play_through_device(held, device));
        }
        let second = document.song().tracks().iter().find(|track| track.name() == OTHER);
        let second = second.expect("the second track").id();
        assert_eq!(document.song().track_clip_count(second), 0, "it has no clips");
        give_engine(&mut document, second, engine);
        let (mut reader, folder) = export_on_computer_with(fluidsynth, document, NO_CLIPS_FOLDER);
        assert_told(&mut reader, ERR_CANT_EXPORT_TITLE, &[ERR_NO_FLUIDSYNTH_TRACKS]);
        assert!(files_in(&folder).is_empty(), "nothing is written");
    }
}

/// A WAV export of a song none of whose tracks has a sound is refused, saying what to choose.
#[test]
fn a_wav_export_of_a_song_with_no_sound_is_refused_saying_why() {
    let mut document = fixtures::empty_set();
    for track in tracks(&document) {
        give_engine(&mut document, track, SoundEngine::Off);
    }
    let (mut reader, folder) = export_without_fluidsynth(document, NO_SOUND_FOLDER);
    assert_told(&mut reader, ERR_CANT_EXPORT_TITLE, &[ERR_NO_FLUIDSYNTH_TRACKS]);
    assert!(files_in(&folder).is_empty(), "nothing is written");
}
