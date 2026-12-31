// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's length as Arrange shows it while nothing plays and as the playing clock shows it: one answer, a scene in
//! which every clip loops lasting its longest clip played once on both.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::lengths::Lengths;
use llamatron_model::objects::clip::LOOP;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::score::PlayableSong;
use llamatron_tests_sets::scenarios::{pattern_of, song_of_pattern};
use llamatron_tests_sets::{test_names, track_id};

/// How many steps the clip's pattern has.
const STEPS: usize = 4;
/// How near two answers in seconds are to count as one.
const SAME_SECONDS: f64 = 1e-9;

/// A song of one scene, its one clip looping.
fn every_clip_loops() -> Setlist {
    let tune = pattern_of(&[Some(1); STEPS], &[]);
    let lead = Instrument::general_midi(None).expect("an instrument");
    let mut set = song_of_pattern(tune, TrackType::Normal, lead);
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scenes()[0].clip_slot(lead).expect("the clip");
    let mut looping = clip.clone();
    looping.set(&LOOP, Some(true)).expect("the clip loops");
    song.replace_or_add_clip(0, lead, looping);
    set
}

#[test]
fn a_scene_whose_every_clip_loops_lasts_on_arrange_as_long_as_on_the_playing_clock() {
    let document = Document::new(every_clip_loops(), None);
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
