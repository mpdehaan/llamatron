// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every step of a clip plays in the clip's scale: the first step, for which the render roots the scale at the step's
//! octave, and each step after, which reads the scale the render kept.

use std::fs::read_to_string;
use std::path::Path;

use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::sound::Sound;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{label_keys, spec};

/// The scenario: a pattern of the degrees one to eight, a step each, played in C Major.
const SCENARIO: &str = "tests/data/a_pattern_in_two_scenes.yml";
/// How far above its first note each note of a major scale is, in half steps, up to the octave.
const MAJOR_SCALE_FROM_ITS_ROOT: [i64; 8] = [0, 2, 4, 5, 7, 9, 11, 12];

/// A note's MIDI number, or nothing for a sound that is not one note.
fn midi_of(sound: &Sound) -> Option<i64> {
    match sound {
        Sound::Note(note) => Some(note.midi),
        _ => None,
    }
}

#[test]
fn every_step_of_a_clip_plays_in_the_clips_scale() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCENARIO);
    let text = read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let song = setlist.get_song(spec::SONG).expect("the scenario's song");
    let seed = 7;
    let realizer = SongRealizer::new(&setlist, song, Some(seed));
    let grid = realizer.render().expect("the scenario renders");
    let clip = grid.rows[0]
        .clip_of(label_keys::LEAD)
        .expect("the first scene's clip");
    let played: Vec<i64> = clip.sounds.iter().filter_map(midi_of).collect();
    let root = played[0];
    let from_the_root: Vec<i64> = played.iter().map(|midi| midi - root).collect();
    assert_eq!(from_the_root, MAJOR_SCALE_FROM_ITS_ROOT);
}
