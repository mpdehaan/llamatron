// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tracks that share a name are exported apart: each MIDI part is named by its track's display name, the name and its
//! place among the tracks sharing it (1742 A).

use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_model::objects::naming::display_name;
use llamatron_playback::constants::spec;
use llamatron_tests::{read_set, test_names, track_id};

/// The scenario: a lead and a bass, each playing a clip in the one scene.
const SCENARIO: &str = "playing/glides_on_and_off.yml";

#[test]
fn tracks_sharing_a_name_are_exported_as_parts_named_apart() {
    let mut setlist = read_set(SCENARIO);
    let bass = track_id(setlist.song(spec::SONG).expect("the song"), test_names::BASS);
    setlist.rename_track(spec::SONG, bass, test_names::LEAD).expect("the bass renamed");
    let song = setlist.song(spec::SONG).expect("the song");
    let grid =
        SongRealizer::new(&setlist, song, Some(TEST_SEED)).render().expect("the song renders");
    let (_, bytes) = song_file(&grid, spec::SONG, SongFileKind::Plain).expect("the file writes");
    let parts: Vec<String> = read_midi(&bytes)
        .expect("the file reads back")
        .parts
        .into_iter()
        .map(|part| part.name)
        .collect();
    let shared = [test_names::LEAD, test_names::LEAD];
    for at in 0..shared.len() {
        let shown = display_name(&shared, at);
        assert!(parts.contains(&shown), "{shown} among {parts:?}");
    }
}
