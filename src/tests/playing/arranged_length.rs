// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's length as Arrange shows it while nothing plays and as the playing clock shows it: one answer, a scene in
//! which every clip loops lasting its longest clip played once on both.

use llamatron_document::Document;
use llamatron_engine::realizer::lengths::Lengths;
use llamatron_playback::realtime::score::PlayableSong;
use llamatron_tests::read_set;

/// The scenario's set: one scene, its one clip looping.
const EVERY_CLIP_LOOPS: &str = "refused/every_clip_loops.yml";
/// How near two answers in seconds are to count as one.
const SAME_SECONDS: f64 = 1e-9;

#[test]
fn a_scene_whose_every_clip_loops_lasts_on_arrange_as_long_as_on_the_playing_clock() {
    let document = Document::new(read_set(EVERY_CLIP_LOOPS), None);
    let (setlist, song) = (document.setlist(), document.song());
    let (no_routes, no_seed) = ([], None);
    let score = PlayableSong::new(setlist, song, &no_routes, no_seed).expect("the scene plays");
    let arranged = Lengths::estimate(setlist, song).song_seconds();
    let arranged = arranged.expect("Arrange shows the scene's length");
    let playing = score.song_seconds();
    assert!(playing > 0.0, "the scene lasts");
    assert!(
        (arranged - playing).abs() < SAME_SECONDS,
        "Arrange {arranged} s, the clock {playing} s"
    );
}
