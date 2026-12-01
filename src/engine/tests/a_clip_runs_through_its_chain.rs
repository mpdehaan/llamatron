// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes run through the chain its scene gives it, and through no other scene's: the render works a clip's
//! chain out once and reads what it kept each time the clip asks again, a chain for each scene and track.

use std::fs::read_to_string;
use std::path::Path;

use llamatron_engine::realizer::SongRealizer;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{label_keys, spec};

/// The scenario: a chord held for a bar, played plain in the first scene and through an Arp in eighth notes in the
/// second and the third.
const SCENARIO: &str = "tests/data/a_chord_arpeggiated.yml";
const EIGHTHS_IN_THE_BAR: usize = 8;

#[test]
fn a_clip_runs_through_its_own_scenes_chain() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCENARIO);
    let text = read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let song = setlist.get_song(spec::SONG).expect("the scenario's song");
    let seed = 7;
    let realizer = SongRealizer::new(&setlist, song, Some(seed));
    let grid = realizer.render().expect("the scenario renders");
    let track = label_keys::LEAD;
    let clips = grid.rows.iter().map(|row| row.clip_of(track));
    let mut played = clips.map(|clip| clip.expect("a clip a scene"));
    let plain = played.next().expect("the first scene");
    let arpeggiated = played.next().expect("the second scene");
    let again = played.next().expect("the third scene");
    assert_eq!(plain.sounds.len(), 1);
    assert_eq!(arpeggiated.sounds.len(), EIGHTHS_IN_THE_BAR);
    assert_eq!(arpeggiated.sounds, again.sounds);
}
