// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets tests start from, built through the program's own objects: the set the program opens, and a song the
//! wizard writes.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;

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
    Fixture { name: WIZARD_SONG, build: || wizard_song(arena_rock(), WIZARD_SEED) },
];

/// The seed of the wizard song the walk of every fixture makes, and of a document's fixed random source.
const WIZARD_SEED: i64 = 1;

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
    let device = MidiDevice::new(port, Some(port.to_string())).expect("the device's settings");
    add_midi_device(document, device);
}

/// A document whose random edits, and the tunes of a new song of the wizard, are the same in every run.
pub fn with_fixed_random(mut document: Document) -> Document {
    *document.random() = MersenneTwister::new(Seed::Whole(WIZARD_SEED.into()));
    document
}

/// A document holding only the song the wizard writes for a subgenre, left wholly to it, from a seed, and turned to it.
pub fn wizard_song(subgenre: &'static Subgenre, seed: i64) -> Document {
    let empty = Setlist::empty().expect("an empty set");
    let choices = WizardChoices::new(subgenre, seed);
    let set = make_song(&empty, &choices, MADE_BY_THE_WIZARD).expect("the set takes the made song");
    let mut document = Document::new(set, None);
    document.select_song(MADE_BY_THE_WIZARD);
    document
}

/// The arena rock subgenre, which the wizard's tests and the walk of every fixture have the wizard write.
pub fn arena_rock() -> &'static Subgenre {
    presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock")
}
