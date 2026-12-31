// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern plays the same notes each time a render plays it: the first time, when its steps' values are worked out,
//! and every time after, when the render reads the values it kept.

use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_playback::constants::spec;
use llamatron_tests_sets::{read_set, test_names, track_id};

/// The scenario: a song whose one track plays the same eight-step pattern in its first scene and in its second.
const SCENARIO: &str = "playing/a_pattern_in_two_scenes.yml";
const PATTERN_STEPS: usize = 8;

#[test]
fn a_pattern_plays_the_same_notes_the_first_time_and_every_time_after() {
    let setlist = read_set(SCENARIO);
    let song = setlist.song(spec::SONG).expect("the scenario's song");
    let realizer = SongRealizer::new(&setlist, song, Some(TEST_SEED));
    let grid = realizer.render().expect("the scenario renders");
    let track = track_id(song, test_names::LEAD);
    let first = grid.rows[0].clip_of(track).expect("the first scene's clip");
    let again = grid.rows[1].clip_of(track).expect("the second scene's clip");
    assert_eq!(first.sounds.len(), PATTERN_STEPS);
    assert_eq!(first.sounds, again.sounds);
}
