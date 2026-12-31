// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The global settings' file: a global setting changed in one run is read in the next, every MIDI Input setting reads
//! back as it was set, nothing is written until a setting changes, and a set that once held the MIDI Input settings
//! opens and saves without them (3637 A). Every file stands in the top folder's scratch folder, never the home folder.

use std::path::{Path, PathBuf};

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::global_file::GlobalFile;
use llamatron_document::Document;
use llamatron_midi::MAX_VELOCITY;
use llamatron_model::file::constants::file_format::{GlobalWords, SetlistWords};
use llamatron_model::file::data::loading::load;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::global::audio_output::{
    ChosenOutput, AUDIO_OUTPUT, AUDIO_OUTPUT_BUFFER, AUDIO_OUTPUT_PAIR,
};
use llamatron_model::objects::global::midi_input::{
    MidiRecording, AUDITION_NOTES, AUDITION_VELOCITY, CHORDS_ENABLED, MIDI_INPUT,
    MIDI_INPUT_CHANNEL, MIDI_RECORDING,
};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::Setlist;

/// Where the tests write global settings' files, in the top folder's scratch folder, which git ignores.
const WORKING_FOLDER: &str = "../../scratch/tests/global_settings";
const SONG: &str = "a song";
/// The input a keyboard plays through, by its name, and the channel it is heard on, from 1.
const INPUT: &str = "a keyboard";
const CHANNEL: i64 = 3;
/// A sound output device, by its name, its second pair of outputs, and a buffer that is not the default.
const SOUND_DEVICE: &str = "an audio interface";
const OUTPUT_PAIR: i64 = 2;
const OUTPUT_BUFFER: i64 = 512;
/// The Audition velocity the global settings start with (3556 A).
const STARTING_VELOCITY: i64 = 100;
/// A version that wrote sets holding the MIDI Input settings.
const VERSION_BEFORE_GLOBAL: &str = "1.1.24";

/// A file of its own for each test in the working folder, none there yet.
fn fresh_path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER);
    std::fs::create_dir_all(&folder).expect("the working folder");
    let path = folder.join(name);
    if path.exists() {
        std::fs::remove_file(&path).expect("the last run's file removed");
    }
    path
}

/// A new set edited under the global settings of a file.
fn set_under(path: &Path) -> Document {
    let mut document = Document::new_set().expect("a new set");
    document.use_global_file(GlobalFile::open(path));
    document
}

/// A global setting changed through the set being edited, as a field's edit changes it, and saved as every edit saves
/// them.
fn change_global(document: &mut Document, channel: i64) {
    let changed =
        document.change_whole_set(|scope, _| scope.global.set(&MIDI_INPUT_CHANNEL, Some(channel)));
    changed.expect("a channel");
    document.save_global_settings().expect("the global settings saved");
}

#[test]
fn a_global_setting_changed_in_one_run_is_read_in_the_next_and_leaves_the_set_unchanged() {
    let path = fresh_path("next_run.yml");
    let mut first_run = set_under(&path);
    change_global(&mut first_run, CHANNEL);
    assert!(!first_run.is_dirty(), "the set has no unsaved changes");
    assert!(first_run.undo().is_none(), "the change is no undo step");
    let next_run = set_under(&path);
    assert_eq!(next_run.global().own(&MIDI_INPUT_CHANNEL), Some(CHANNEL));
}

/// The sound output chosen reads back from the global settings' file, and is in no set saved under them; a file without
/// it opens on the computer's default device and its first pair of outputs.
#[test]
fn the_sound_output_chosen_is_saved_in_the_global_settings_and_never_in_a_set() {
    let path = fresh_path("sound_output.yml");
    let mut document = set_under(&path);
    assert_eq!(document.global().audio_output(), ChosenOutput::first_pair_of(None));
    let device = Some(SOUND_DEVICE.to_string());
    let chosen = ChosenOutput { device, pair: OUTPUT_PAIR, buffer: OUTPUT_BUFFER };
    let changed = document.change_whole_set(|scope, _| {
        scope.global.set(&AUDIO_OUTPUT, chosen.device.clone())?;
        scope.global.set(&AUDIO_OUTPUT_PAIR, Some(chosen.pair))?;
        scope.global.set(&AUDIO_OUTPUT_BUFFER, Some(chosen.buffer))
    });
    changed.expect("a sound output");
    document.save_global_settings().expect("the global settings saved");
    assert_eq!(set_under(&path).global().audio_output(), chosen);
    assert!(!document.file_text().contains(SOUND_DEVICE), "the set does not name it");
}

#[test]
fn the_global_settings_start_with_audition_velocity_100_and_write_no_file_until_one_changes() {
    let path = fresh_path("first_start.yml");
    let mut document = set_under(&path);
    assert_eq!(document.global().own(&AUDITION_VELOCITY), Some(STARTING_VELOCITY));
    document.save_global_settings().expect("nothing to save");
    assert!(!path.exists(), "no file until a global setting changes");
    change_global(&mut document, CHANNEL);
    assert!(path.exists(), "the file made once a global setting changed");
}

/// Global settings with every MIDI Input setting changed from its start, Recording set to a way.
fn every_setting_changed(recording: MidiRecording) -> GlobalSettings {
    let mut global = GlobalSettings::new();
    global.set(&MIDI_INPUT, Some(INPUT.to_string())).expect("an input");
    global.set(&MIDI_INPUT_CHANNEL, Some(CHANNEL)).expect("a channel");
    global.set(&MIDI_RECORDING, Some(recording)).expect("a way of Recording");
    global.set(&AUDITION_NOTES, Some(false)).expect("Audition notes off");
    global.set(&CHORDS_ENABLED, Some(true)).expect("Chords enabled on");
    global.set(&AUDITION_VELOCITY, None).expect("the keyboard's own velocity");
    global
}

#[test]
fn every_midi_input_setting_reads_back_from_the_global_settings_file_as_it_was_set() {
    for recording in MidiRecording::ALL.iter().copied() {
        let global = every_setting_changed(recording);
        let read = GlobalSettings::read_text(&global.to_text()).expect("the file reads");
        assert_changed_settings_read(&read, recording);
    }
}

/// A whole number past the numbers a setting takes opens as the highest it takes, one of more places than 64 bits hold
/// too, whose lowest 64 bits are a velocity.
#[test]
fn a_number_past_a_settings_range_opens_as_its_highest_however_large() {
    let past_64_bits = (1i128 << u64::BITS) + i128::from(STARTING_VELOCITY);
    for written in [i128::from(MAX_VELOCITY) + 1, past_64_bits] {
        let text = format!("{}: {written}", GlobalWords::AUDITION_VELOCITY);
        let read = GlobalSettings::read_text(&text).expect("the file reads");
        assert_eq!(read.own(&AUDITION_VELOCITY), Some(MAX_VELOCITY), "{written}");
    }
}

/// Every MIDI Input setting read back as `every_setting_changed` set it.
fn assert_changed_settings_read(read: &GlobalSettings, recording: MidiRecording) {
    assert_eq!(read.own(&MIDI_INPUT), Some(INPUT.to_string()));
    assert_eq!(read.own(&MIDI_INPUT_CHANNEL), Some(CHANNEL));
    assert_eq!(read.get(&MIDI_RECORDING), recording);
    assert!(!read.get(&AUDITION_NOTES));
    assert!(read.get(&CHORDS_ENABLED));
    assert_eq!(read.own(&AUDITION_VELOCITY), None, "the keyboard's own velocity");
}

#[test]
fn a_set_saved_with_its_own_midi_input_settings_opens_and_saves_without_them() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_starting_song(SONG).expect("a song");
    let mut data = set.to_data();
    data.set(SetlistWords::VERSION, Data::text(VERSION_BEFORE_GLOBAL));
    data.set(GlobalWords::MIDI_INPUT, Data::text(INPUT));
    data.set(GlobalWords::MIDI_INPUT_CHANNEL, Data::Whole(i128::from(CHANNEL)));
    let path = fresh_path("older_set.yml");
    std::fs::write(&path, dump_file_layout(&as_file_layout(&data))).expect("the older set written");
    let opened = Document::open(&path).expect("the older set opens");
    assert_eq!(opened.global().own(&MIDI_INPUT), None, "the set's own input is not taken");
    let saved = load(&opened.file_text()).expect("the saved set reads back");
    for name in GlobalSettings::names() {
        assert_eq!(saved.get(name), None, "{name} is not saved in the set");
    }
}
