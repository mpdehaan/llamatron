// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song imported under a name a song of the set has, in any capitals, takes its copy's name: a hyphen and the next
//! free number from 2, as song-2.

use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::import::MidiImport;
use llamatron_importers::writing::add_imported;
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::read_set;

use super::midi_file;

/// The scenario: a lead and a bass, each playing a clip in the one scene, its song named song.
const SCENARIO: &str = "playing/glides_on_and_off.yml";
/// The song's name in capitals, and the names the song's imports take.
const SONG_IN_CAPITALS: &str = "SONG";
const FIRST_COPY: &str = "song-2";
const FIRST_COPY_IN_CAPITALS: &str = "SONG-2";
const SECOND_COPY: &str = "song-3";

/// The set's song exported as a MIDI file and imported back under a name.
fn import_of(set: &Setlist, name: &str) -> llamatron_importers::writing::ImportedSong {
    let import =
        MidiImport::new(&midi_file(set, SongFileKind::Plain)).expect("the file reads back");
    import.imported(set, &import.choices(name)).song
}

#[test]
fn a_song_imported_under_a_name_the_set_has_takes_a_hyphen_and_the_next_free_number() {
    let setlist = read_set(SCENARIO);
    assert_eq!(import_of(&setlist, spec::SONG).name, FIRST_COPY);
    assert_eq!(import_of(&setlist, SONG_IN_CAPITALS).name, FIRST_COPY_IN_CAPITALS);
    let with_copy =
        add_imported(&setlist, &import_of(&setlist, spec::SONG)).expect("the set takes the song");
    assert!(with_copy.song(FIRST_COPY).is_some(), "{FIRST_COPY} added");
    assert_eq!(import_of(&with_copy, spec::SONG).name, SECOND_COPY);
}
