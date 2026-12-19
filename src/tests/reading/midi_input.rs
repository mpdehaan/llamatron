// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Set page's MIDI Input settings in the set's file: each changed from its default reads back as it was set, every
//! way of Recording among them, and a set that never set them reads back with their defaults.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::midi_input::{
    MidiRecording, AUDITION_NOTES, CHORDS_ENABLED, MIDI_INPUT, MIDI_INPUT_CHANNEL, MIDI_RECORDING,
};
use llamatron_model::objects::setlist::Setlist;

const SONG: &str = "a song";
/// The input a keyboard plays through, by its name, and the channel it is heard on, from 1.
const INPUT: &str = "a keyboard";
const CHANNEL: i64 = 3;

/// A set of one song, as a new set starts.
fn new_set() -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_starting_song(SONG).expect("a song");
    set
}

/// The set as its saved file reads back.
fn saved_and_read(set: &Setlist) -> Setlist {
    let written = dump_file_layout(&as_file_layout(&set.to_data()));
    Setlist::read_text(&written).expect("a saved set reads")
}

#[test]
fn the_midi_input_settings_read_back_as_they_were_set() {
    for recording in MidiRecording::ALL.iter().copied() {
        let mut set = new_set();
        set.set(&MIDI_INPUT, Some(INPUT.to_string())).expect("an input");
        set.set(&MIDI_INPUT_CHANNEL, Some(CHANNEL)).expect("a channel");
        set.set(&MIDI_RECORDING, Some(recording)).expect("a way of Recording");
        set.set(&AUDITION_NOTES, Some(false)).expect("Audition notes off");
        set.set(&CHORDS_ENABLED, Some(true)).expect("Chords enabled on");
        let read = saved_and_read(&set);
        assert_eq!(read.own(&MIDI_INPUT), Some(INPUT.to_string()));
        assert_eq!(read.own(&MIDI_INPUT_CHANNEL), Some(CHANNEL));
        assert_eq!(read.get(&MIDI_RECORDING), recording);
        assert!(!read.get(&AUDITION_NOTES));
        assert!(read.get(&CHORDS_ENABLED));
    }
}

#[test]
fn a_set_that_never_set_its_midi_input_reads_back_with_the_defaults() {
    let read = saved_and_read(&new_set());
    assert_eq!(read.own(&MIDI_INPUT), None);
    assert_eq!(read.own(&MIDI_INPUT_CHANNEL), None);
    assert_eq!(read.get(&MIDI_RECORDING), MidiRecording::Off);
    assert!(read.get(&AUDITION_NOTES), "Audition notes is on by default (MIDI-1.15)");
    assert!(!read.get(&CHORDS_ENABLED));
}
