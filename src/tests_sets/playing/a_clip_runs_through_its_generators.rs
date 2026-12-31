// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes run through the generators that its scene gives it, one after another, and through no other scene's.

use llamatron_playback::constants::spec;
use llamatron_tests_sets::scenarios::{heard_chords, rendered};
use llamatron_tests_sets::{read_set, test_names, track_id};

const SCENARIO: &str = "playing/chords_through_generators.yml";

/// A scene's name, and the notes that its clip strikes one after another, as half steps above the C it is written on.
type HeardScene = (&'static str, &'static [&'static [i64]]);

const C: i64 = 60;
const C_AND_F: &[&[i64]] = &[&[0, 4, 7], &[5, 9, 12]];
const C_AND_F_VOICED: &[&[i64]] = &[&[0, 4, 7], &[0, 5, 9]];
const C_AND_F_ARPEGGIATED: &[&[i64]] = &[&[0], &[4], &[7], &[0], &[5], &[9], &[12], &[5]];

const HEARD_SCENES: &[HeardScene] = &[
    ("as written", C_AND_F),
    ("arpeggiated once", C_AND_F_ARPEGGIATED),
    ("arpeggiated again", C_AND_F_ARPEGGIATED),
    ("voiced nearest", C_AND_F_VOICED),
    ("voiced between limits", &[&[4, 7, 12], &[5, 9, 12]]),
    ("voiced between limits too near", &[&[4, 7], &[5, 9]]),
    ("strummed as written", C_AND_F),
    ("voiced and strummed", C_AND_F_VOICED),
    ("made chords and voiced", C_AND_F_VOICED),
    ("voiced and arpeggiated", &[&[0], &[4], &[7], &[0], &[0], &[5], &[9], &[0]]),
];

#[test]
fn a_clip_runs_through_its_own_scenes_generators() {
    let set = read_set(SCENARIO);
    let song = set.song(spec::SONG).expect("the scenario's song");
    let lead = track_id(song, test_names::LEAD);
    let grid = rendered(&set);
    assert_eq!(grid.rows.len(), HEARD_SCENES.len());
    for (scene, (name, expected)) in grid.rows.iter().zip(HEARD_SCENES) {
        assert_eq!(scene.name, *name);
        let heard: Vec<Vec<i64>> = heard_chords(scene.clip_of(lead).expect("a clip"))
            .into_iter()
            .map(|(_, pitches)| pitches.iter().map(|pitch| pitch - C).collect())
            .collect();
        assert_eq!(heard, *expected, "{name}");
    }
}
