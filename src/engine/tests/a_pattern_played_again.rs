// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern plays the same notes each time a render plays it: the first time, when its steps' values are worked out,
//! and every time after, when the render reads the values it kept.

use std::fs::read_to_string;
use std::path::Path;

use llamatron_engine::realizer::SongRealizer;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{label_keys, spec};

/// The scenario: a song whose one track plays the same eight-step pattern in its first scene and in its second.
const SCENARIO: &str = "tests/data/a_pattern_in_two_scenes.yml";
const PATTERN_STEPS: usize = 8;

#[test]
fn a_pattern_plays_the_same_notes_the_first_time_and_every_time_after() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCENARIO);
    let text = read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let song = setlist.get_song(spec::SONG).expect("the scenario's song");
    let seed = 7;
    let realizer = SongRealizer::new(&setlist, song, Some(seed));
    let grid = realizer.render().expect("the scenario renders");
    let track = label_keys::LEAD;
    let first = grid.rows[0].clip_of(track).expect("the first scene's clip");
    let again = grid.rows[1]
        .clip_of(track)
        .expect("the second scene's clip");
    assert_eq!(first.sounds.len(), PATTERN_STEPS);
    assert_eq!(first.sounds, again.sounds);
}
