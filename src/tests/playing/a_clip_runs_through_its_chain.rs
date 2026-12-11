// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes run through the chain its scene gives it, and through no other scene's: the render works a clip's
//! chain out once and reads what it kept each time the clip asks again, a chain for each scene and track.

use llamatron_engine::realizer::SongRealizer;
use llamatron_tests::{read_set, test_names, RENDER_SEED};
use llamatron_tracker::constants::spec;

/// The scenario: a chord held for a bar, played plain in the first scene and through an Arp in eighth notes in the
/// second and the third.
const SCENARIO: &str = "playing/a_chord_arpeggiated.yml";
const EIGHTHS_IN_THE_BAR: usize = 8;

#[test]
fn a_clip_runs_through_its_own_scenes_chain() {
    let setlist = read_set(SCENARIO);
    let song = setlist.song(spec::SONG).expect("the scenario's song");
    let realizer = SongRealizer::new(&setlist, song, Some(RENDER_SEED));
    let grid = realizer.render().expect("the scenario renders");
    let track = test_names::LEAD;
    let clips = grid.rows.iter().map(|row| row.clip_of(track));
    let mut played = clips.map(|clip| clip.expect("a clip a scene"));
    let plain = played.next().expect("the first scene");
    let arpeggiated = played.next().expect("the second scene");
    let again = played.next().expect("the third scene");
    assert_eq!(plain.sounds.len(), 1);
    assert_eq!(arpeggiated.sounds.len(), EIGHTHS_IN_THE_BAR);
    assert_eq!(arpeggiated.sounds, again.sounds);
}
