// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A hardware synth heard through an audio input, as a person hears it: while the song is stopped, through its track's
//! effects, in time with the built-in tracks, and in the WAV export, which records the song in real time; and what
//! happens where the interface is unplugged or some of the sound is lost.

use std::path::Path;
use std::time::{Duration, Instant};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_document::testing::test_names;
use llamatron_document::Document;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_midi::{CONTROL_CHANGE, ENDING_CONTROLS, KIND_MASK, NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::LiveResponsivenessWords;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::PAN;
use llamatron_model::objects::song::LIVE_RESPONSIVENESS;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::realtime::sound_devices::{connect_test_inputs, connected_inputs};
use llamatron_playback::stand_in;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::ERR_CANT_EXPORT_TITLE;
use llamatron_strings::midi_devices::{
    ERR_INPUT_TITLE, MSG_AUDIO_INPUT_LABEL, MSG_MIDI_DEVICE_LABEL,
};
use llamatron_strings::synths::{MSG_DEVICE_LABEL, MSG_ENGINE_LABEL, MSG_LATENCY_LABEL};
use llamatron_strings::text::labels::{MSG_NAME_LABEL, MSG_OTHER_TRACK_ENGINE};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_tests::scenarios::{pattern_of, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};

use super::choose;
use super::effect_slots::choose_effect;
use super::export_progress::{shown_progress, wait_until_part_is_made};
use super::exporting::{begin_export, empty_folder, end_export, files_in};
use super::midi_devices::{
    delete_device, fresh_folder, open_midi_page, plug_in_interface, press_button, press_measure,
    start_window, type_in, wait_for_measurement, BASS_SYNTH, INTERFACE, PORT, REVERB,
};
use super::part_tiles::choose_in;
use crate::testing::UiDescriptionReader;
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::UiUserInput;
use crate::window::keyboard_keys_tests::{pressed, released, G};
use crate::window::UiWindow;

/// The track beside the built-in one, which the tests play the hardware synth on.
const HARDWARE: &str = "bass part";
/// The Pan that plays on both sides alike.
const CENTER: i64 = 50;
/// How long after its note the synth is heard, in milliseconds.
const SYNTH_MILLISECONDS: i64 = 12;
/// The most the two tracks may be apart to be heard together, in seconds.
const TOGETHER_SECONDS: f64 = 0.005;
/// A track has started once it is louder than this share of its loudest.
const STARTED: f64 = 0.2;
/// The two sides of a sound, left and right.
const STEREO: usize = 2;
/// The bytes of a WAV file before its samples, and where among them its sample rate is.
const HEADER_BYTES: usize = 44;
const RATE_BYTES: std::ops::Range<usize> = 24..28;
const HIGHEST_SAMPLE: f64 = 32_767.0;
/// How long the song's one bar lasts, and the moment in it, after its one note, at which only an effect still sounds.
const SONG_SECONDS: f64 = 2.0;
const LONG_AFTER_NOTE: f64 = 1.5;
/// The least that is heard of a sound, as a share of full scale.
const HEARD: f64 = 0.001;
/// How long a test waits for what it waits for, many times longer than it takes.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// How many recordings are made at most.
const MOST_RECORDINGS: usize = 3;

/// The tests' song with no built-in track, the hardware synth's in the center.
fn hardware_song() -> Document {
    song(None, CENTER)
}

/// The tests' song, a note at the start of its one bar on a built-in synth, or with no built-in track; and the same
/// note on a hardware synth's track; the two at the Pans given.
fn song(built_in_pan: Option<i64>, hardware_pan: i64) -> Document {
    song_of_beats(&[Some(1), None, None, None], built_in_pan, hardware_pan)
}

/// The tests' song with bars of its own, by the degree of each of their beats, none for a rest.
fn song_of_beats(beats: &[Option<i64>], built_in_pan: Option<i64>, hardware_pan: i64) -> Document {
    let oscillators = settings(&[(spec::TYPE, Data::text(spec::BASIC))]);
    let sound = built_in(settings(&[(OSCILLATORS, oscillators)]));
    let mut set = song_of_pattern(pattern_of(beats, &[]), TrackType::Normal, sound);
    let name = set.song_names()[0].to_string();
    let song = set.song_mut(&name).expect("the song");
    let lead = song.track_ids()[0];
    let hardware = song.copy_track(lead, HARDWARE).expect("the lead's copy");
    if built_in_pan.is_none() {
        song.remove_track(lead);
    }
    let pans = [(hardware, Some(hardware_pan)), (lead, built_in_pan)];
    for (track, pan) in pans.into_iter().filter(|(_, pan)| pan.is_some()) {
        let key = InstrumentOwner { song: &name, track }.key();
        set.change_instrument(&key, |held| held.set(&PAN, pan)).expect("a pan");
    }
    Document::new(set, None)
}

/// The window on a song whose hardware track plays through a synth set up as a person sets it up, its latency typed.
fn reader_with_synth(document: Document) -> UiDescriptionReader {
    let mut reader = reader_at_new_synth(document);
    type_in(&mut reader, MSG_LATENCY_LABEL, SYNTH_MILLISECONDS);
    save_synth(&mut reader);
    reader
}

/// The window on a song whose hardware track plays through a synth whose latency is measured, so that its notes are
/// recorded at their own times.
fn reader_with_measured_synth(document: Document) -> UiDescriptionReader {
    let mut reader = reader_at_new_synth(document);
    press_measure(&mut reader);
    wait_for_measurement(&mut reader);
    save_synth(&mut reader);
    reader
}

/// The synth on the page saved, the hardware track then playing through it.
fn save_synth(reader: &mut UiDescriptionReader) {
    press_button(reader, Command::SaveDevice);
    assert_eq!(reader.value(MSG_DEVICE_LABEL), Some(BASS_SYNTH), "{:?}", reader.status());
}

/// The window where a new synth is set up on a song's hardware track: on the first port, into the interface's first
/// input.
fn reader_at_new_synth(document: Document) -> UiDescriptionReader {
    let folder = fresh_folder();
    plug_in_interface(Some(SYNTH_MILLISECONDS));
    let mut reader = start_window(UiWindow::new(SetSession::new(document)), &folder);
    open_midi_page(&mut reader, HARDWARE);
    type_in(&mut reader, MSG_NAME_LABEL, BASS_SYNTH);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    reader
}

/// The interface's id, as the computer gives it.
fn interface_id() -> String {
    connected_inputs().first().expect("the interface").id.clone()
}

/// The window ticking until something is so of it.
fn wait_until(
    reader: &mut UiDescriptionReader,
    what: &str,
    is_so: impl Fn(&mut UiDescriptionReader) -> bool,
) {
    let began = Instant::now();
    while !is_so(reader) {
        assert!(began.elapsed() < LONGEST_WAIT, "{what}: {:?}", reader.status());
        reader.tick_frame();
    }
}

/// A WAV file read back: its rate, and its frames, left and right, as shares of full scale.
struct UiWrittenSound {
    rate: f64,
    frames: Vec<[f64; STEREO]>,
}

impl UiWrittenSound {
    /// The one file in a folder.
    fn read(folder: &Path) -> UiWrittenSound {
        let files = files_in(folder);
        assert_eq!(files.len(), 1, "one file is written: {files:?}");
        let bytes = std::fs::read(folder.join(&files[0])).expect("the file reads");
        let rate = bytes[RATE_BYTES].try_into().expect("four bytes");
        let samples: Vec<f64> = bytes[HEADER_BYTES..]
            .as_chunks()
            .0
            .iter()
            .map(|pair| f64::from(i16::from_le_bytes(*pair)) / HIGHEST_SAMPLE)
            .collect();
        let frames = samples.as_chunks().0.to_vec();
        UiWrittenSound { rate: f64::from(u32::from_le_bytes(rate)), frames }
    }

    /// The seconds after its start at which a side starts to sound.
    fn start_of(&self, side: usize) -> f64 {
        let loudest = self.frames.iter().map(|frame| frame[side].abs()).fold(0.0, f64::max);
        assert!(loudest > HEARD, "side {side} is heard");
        let is_started = |frame: &[f64; STEREO]| frame[side].abs() > loudest * STARTED;
        let first = self.frames.iter().position(is_started).expect("the side sounds");
        first as f64 / self.rate
    }

    /// The loudest sample from a moment on, in seconds.
    fn peak_after(&self, seconds: f64) -> f64 {
        let late = self.frames.iter().skip((seconds * self.rate) as usize).flatten();
        late.fold(0.0, |most, sample| most.max(sample.abs()))
    }
}

/// A song with a synth on an audio input, its latency measured, is recorded once in real time, the dialog naming the
/// synth; the file has the built-in track and the synth, each on its side, starting together at the song's start.
#[test]
fn a_song_with_an_audio_input_is_recorded_in_time_with_its_built_in_tracks() {
    let (left, right) = (0, 100);
    let mut reader = reader_with_measured_synth(song(Some(left), right));
    let folder = empty_folder("recorded in time", ExportKind::Wav);
    let began = Instant::now();
    begin_export(&mut reader, ExportKind::Wav, &folder);
    let line = &reader.dialog_lines()[0];
    assert!(line.starts_with(&format!("Recording {BASS_SYNTH} ")), "{line}");
    end_export(&mut reader);
    assert!(!reader.is_subwindow_open(), "{:?}", reader.subwindow_rows());
    assert!(began.elapsed().as_secs_f64() > SONG_SECONDS, "it plays in real time");
    let sound = UiWrittenSound::read(&folder);
    let starts = [sound.start_of(0), sound.start_of(1)];
    assert!((starts[0] - starts[1]).abs() < TOGETHER_SECONDS, "they start at {starts:?}");
    assert!(starts[1] < TOGETHER_SECONDS * 2.0, "at the song's start: {starts:?}");
}

/// An effect in the first slot of an input's track is heard on it in the export: it rings on after the note has ended,
/// when the synth itself is silent.
#[test]
fn the_effects_of_an_inputs_track_are_in_the_export() {
    let mut reader = reader_with_synth(hardware_song());
    let first = 1;
    choose_effect(&mut reader, first, REVERB);
    let folder = empty_folder("recorded with an effect", ExportKind::Wav);
    begin_export(&mut reader, ExportKind::Wav, &folder);
    end_export(&mut reader);
    let wet = UiWrittenSound::read(&folder);
    assert!(wet.peak_after(LONG_AFTER_NOTE) > HEARD, "the reverb rings on");
}

/// While nothing plays, a synth that a MIDI keyboard's key sounds is heard through its track, and is silent again once
/// the key is let go.
#[test]
fn a_synth_is_heard_while_the_song_is_stopped() {
    let mut reader = reader_with_synth(hardware_song());
    let is_sounding = |reader: &mut UiDescriptionReader| {
        reader.frame().output.is_some_and(|output| output.is_sounding)
    };
    reader.take_midi_key(pressed(G));
    wait_until(&mut reader, "the synth is heard", is_sounding);
    assert!(!reader.window().is_playing());
    let id = interface_id();
    assert_eq!(stand_in::open_streams(&id), 1, "it is heard once");
    reader.take_midi_key(released(G));
    wait_until(&mut reader, "the synth is silent", |reader| !is_sounding(reader));
}

/// How many notes the synth's port has been sent.
fn notes_sent() -> usize {
    let sent = stand_in::sent_messages();
    sent.iter().filter(|(port, _, data)| port == PORT && data[0] & KIND_MASK == NOTE_ON).count()
}

/// Listen, with no Device chosen, plays the preview on the synth that the block's own settings say, and the bar of its
/// input moves with it and is empty once it is silent.
#[test]
fn listen_is_heard_through_the_settings_shown_and_moves_the_levels_bar() {
    let mut reader = reader_with_synth(hardware_song());
    choose_in(&mut reader, MSG_DEVICE_LABEL, MSG_NONE_SHOWN);
    let level = |reader: &mut UiDescriptionReader| {
        reader.frame().input_levels.first().copied().unwrap_or_default()
    };
    assert_eq!(level(&mut reader), 0);
    let sent = notes_sent();
    reader.send(choose(Command::Listen));
    wait_until(&mut reader, "the bar moves", |reader| level(reader) > 0);
    assert!(notes_sent() > sent);
    reader.send(choose(Command::Stop));
    wait_until(&mut reader, "the bar is empty", |reader| level(reader) == 0);
}

/// A device taken off its track while two tracks play it, one of them through the other's instrument, by Delete or by New
/// Device, is sent no more notes and has none left down, from the moment the song's Live response says: before the second
/// beat of the next bar, or at once, well before the next bar.
#[test]
fn a_device_taken_off_its_track_while_it_plays_ends_its_notes() {
    let (bars, beats_a_bar, tracks) = (3, 4, 2);
    let beats = vec![Some(1); bars * beats_a_bar];
    let beat_seconds = SONG_SECONDS / beats_a_bar as f64;
    let delete: fn(&mut UiDescriptionReader) = delete_device;
    let clear: fn(&mut UiDescriptionReader) = |reader| press_button(reader, Command::NewDevice);
    for (response, take_off, last_moment) in [
        (LiveResponsivenessWords::NEXT_BAR, delete, SONG_SECONDS + beat_seconds),
        (LiveResponsivenessWords::ASAP, delete, SONG_SECONDS - beat_seconds),
        (LiveResponsivenessWords::ASAP, clear, SONG_SECONDS - beat_seconds),
    ] {
        let mut document = song_of_beats(&beats, Some(CENTER), CENTER);
        let name = document.current_song_name().to_string();
        document.change_set(|set| {
            let song = set.song_mut(&name).expect("the song");
            let chosen = ClosedSet::from_word(response);
            song.set(&LIVE_RESPONSIVENESS, chosen).expect("a Live response");
        });
        let mut reader = reader_with_synth(document);
        reader.send(choose(Command::BackToArrange));
        assert!(reader.open_instrument(test_names::LEAD));
        choose_in(&mut reader, MSG_ENGINE_LABEL, MSG_OTHER_TRACK_ENGINE);
        let before = stand_in::sent_messages().len();
        let sent = notes_sent();
        reader.play_song();
        open_midi_page(&mut reader, HARDWARE);
        wait_until(&mut reader, "both tracks play", |_| notes_sent() >= sent + tracks);
        take_off(&mut reader);
        let taken_off = Instant::now();
        // A note sent on the second beat of the next bar, the first that must not be, has begun and ended by then.
        let next_bar_half_played = SONG_SECONDS + 2.0 * beat_seconds;
        wait_until(&mut reader, "half of the next bar has passed", |_| {
            taken_off.elapsed().as_secs_f64() > next_bar_half_played
        });

        let played = stand_in::sent_messages().split_off(before);
        let moments = |kind: u8| -> Vec<f64> {
            let is_kind = |data: &[u8]| data[0] & KIND_MASK == kind;
            let of_kind = played.iter().filter(|(port, _, data)| port == PORT && is_kind(data));
            of_kind.map(|(_, at, _)| *at).collect()
        };
        let (starts, ends) = (moments(NOTE_ON), moments(NOTE_OFF));
        assert_eq!(ends.len(), starts.len(), "{response:?}: each note ends");
        let first = starts.iter().copied().fold(f64::MAX, f64::min);
        let last_end = ends.iter().copied().fold(f64::MIN, f64::max) - first;
        assert!(last_end < last_moment, "{response}: {starts:?} end at {ends:?}");
    }
}

/// The interface unplugged, as the computer and an open stream on it tell of it.
fn unplug_interface() {
    let id = interface_id();
    connect_test_inputs(&[]);
    stand_in::unplug(&id);
}

/// With the interface unplugged while the song plays, a dialog says what is missing, notes are still sent to the synth,
/// and the WAV export is refused with no file.
#[test]
fn an_interface_unplugged_is_told_and_midi_is_still_sent() {
    let mut reader = reader_with_synth(hardware_song());
    reader.send(choose(Command::Play));
    let id = interface_id();
    wait_until(&mut reader, "the input is open", |_| stand_in::open_streams(&id) > 0);
    unplug_interface();
    wait_until(&mut reader, "a dialog opens", |reader| reader.is_subwindow_open());
    assert_eq!(reader.subwindow_title(), Some(ERR_INPUT_TITLE));
    let missing = format!("Audio input is not connected: {}", INTERFACE.0);
    assert_eq!(reader.subwindow_rows(), [format!("{missing}. MIDI is still sent.")]);
    reader.press(Key::Enter);
    reader.send(choose(Command::Stop));
    let sent = notes_sent();
    reader.send(choose(Command::Play));
    wait_until(&mut reader, "a note is sent", |_| notes_sent() > sent);
    reader.send(choose(Command::Stop));

    let folder = empty_folder("interface unplugged", ExportKind::Wav);
    begin_export(&mut reader, ExportKind::Wav, &folder);
    end_export(&mut reader);
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_EXPORT_TITLE));
    assert_eq!(reader.subwindow_rows(), [missing]);
    assert!(files_in(&folder).is_empty());
}

/// Wait until a recording has the input open and its song under way, then lose some of the input's sound.
fn lose_some_sound(reader: &mut UiDescriptionReader) {
    wait_until_part_is_made(reader);
    stand_in::drop_out(&interface_id());
}

/// A recording that loses some of its sound starts again from the song's start, and the file written has the synth's
/// note at its start, a mono input's in the center, and silence once the note has ended.
#[test]
fn a_recording_that_loses_sound_starts_again_and_has_a_mono_input_in_the_center() {
    let mut reader = reader_with_measured_synth(hardware_song());
    let folder = empty_folder("recorded again", ExportKind::Wav);
    begin_export(&mut reader, ExportKind::Wav, &folder);
    wait_until_part_is_made(&mut reader);
    let sent = notes_sent();
    lose_some_sound(&mut reader);
    wait_until(&mut reader, "the note is played again", |_| notes_sent() > sent);
    end_export(&mut reader);
    let dry = UiWrittenSound::read(&folder);
    assert!(dry.start_of(0) < TOGETHER_SECONDS * 2.0);
    let widest = dry.frames.iter().map(|[left, right]| (left - right).abs()).fold(0.0, f64::max);
    assert!(widest < HEARD, "both sides are the same: {widest}");
    assert!(dry.peak_after(LONG_AFTER_NOTE) < HEARD);
}

/// Where each recording loses some of its sound, the export says so and writes no file.
#[test]
fn a_recording_that_loses_sound_each_time_writes_no_file() {
    let mut reader = reader_with_synth(hardware_song());
    let folder = empty_folder("sound lost", ExportKind::Wav);
    begin_export(&mut reader, ExportKind::Wav, &folder);
    for _ in 1..=MOST_RECORDINGS {
        lose_some_sound(&mut reader);
        wait_until(&mut reader, "the recording is left", |reader| {
            shown_progress(reader).is_none_or(|(percent, _)| percent == 0)
        });
    }
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_EXPORT_TITLE));
    let said =
        format!("Sound was lost in all {MOST_RECORDINGS} recordings, so no file was written");
    assert_eq!(reader.subwindow_rows(), [said]);
    assert!(files_in(&folder).is_empty());
}

/// Cancel, closing the window and an interface unplugged each end a recording with no file, every note of the synth
/// silenced after its last.
#[test]
fn a_recording_that_is_ended_leaves_no_file_and_no_note() {
    type UiRecordingEnd = fn(&mut UiDescriptionReader);
    let ends: &[(&str, UiRecordingEnd)] = &[
        ("recording cancelled", |reader| {
            reader.send(choose(Command::Cancel));
        }),
        ("recording unplugged", |_| unplug_interface()),
        ("recording closed", |reader| {
            reader.send(UiUserInput::Closing);
            // The question about unsaved changes, answered to quit without saving.
            assert_eq!(reader.send(choose(Command::Discard)), [UiEngineRequest::Quit]);
        }),
    ];
    for (way, end) in ends {
        let mut reader = reader_with_synth(hardware_song());
        let folder = empty_folder(way, ExportKind::Wav);
        begin_export(&mut reader, ExportKind::Wav, &folder);
        wait_until_part_is_made(&mut reader);
        end(&mut reader);
        end_export(&mut reader);
        assert!(files_in(&folder).is_empty(), "{way}: {:?}", files_in(&folder));
        let sent = stand_in::sent_messages();
        let last_of = |is_one: &dyn Fn(&[u8]) -> bool| {
            sent.iter()
                .filter(|(port, _, data)| port == PORT && is_one(data))
                .map(|(_, at, _)| *at)
                .fold(f64::MIN, f64::max)
        };
        let last_note = last_of(&|data| data[0] & KIND_MASK == NOTE_ON);
        let last_silence = last_of(&|data| {
            data[0] & KIND_MASK == CONTROL_CHANGE && ENDING_CONTROLS.contains(&data[1])
        });
        assert!(last_silence > last_note, "{way}: silenced at {last_silence} after {last_note}");
    }
}
