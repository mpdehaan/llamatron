// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets tests start from: the set the program opens, built through the program's own objects, and a whole rock song
//! read from the file it was saved in.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::Setlist;

use crate::testing::test_names::{EMPTY_SET, MADE_BY_THE_WIZARD, WIZARD_SONG};
use crate::Document;

/// A fixture by its name, and the function that builds it.
pub struct Fixture {
    pub name: &'static str,
    pub build: fn() -> Document,
}

/// Every fixture, for a test that walks them all.
pub const FIXTURES: [Fixture; 2] = [
    Fixture { name: EMPTY_SET, build: empty_set },
    Fixture { name: WIZARD_SONG, build: wizard_song },
];

/// The seed of a document's fixed random source.
const FIXED_SEED: i64 = 1;

/// The file of the rock song: the song that the song wizard wrote for arena rock from seed 1, as the program saved it.
const WIZARD_SONG_FILE: &str = include_str!("wizard_song.yml");

/// A set as the program opens one: a song of a main track playing a pattern of the root on each beat, in C major.
pub fn empty_set() -> Document {
    Document::new_set().expect("a new set")
}

/// A MIDI device added to those that a document's sets are played through.
pub fn add_midi_device(document: &mut Document, device: MidiDevice) {
    let added =
        document.change_whole_set(|edited, _| edited.global.midi_devices_mut().save(None, device));
    added.expect("the device is saved");
}

/// A MIDI device of its MIDI port's name added to those that a document's sets are played through.
pub fn add_device_of_port(document: &mut Document, port: &str) {
    add_midi_device(document, MidiDevice::new(port, port));
}

/// A document whose random edits are the same in every run.
pub fn with_fixed_random(mut document: Document) -> Document {
    *document.random() = MersenneTwister::new(Seed::Whole(FIXED_SEED.into()));
    document
}

/// A document of one whole rock song alone, turned to it: eleven scenes and thirteen tracks, drums, melodies and chords
/// among them, on patterns and General MIDI sounds.
pub fn wizard_song() -> Document {
    let set = Setlist::read_text(WIZARD_SONG_FILE).expect("the rock song's file is a set");
    let mut document = Document::new(set, None);
    document.select_song(MADE_BY_THE_WIZARD);
    document
}
