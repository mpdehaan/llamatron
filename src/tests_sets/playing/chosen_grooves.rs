// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The groove a clip plays with: its track's, else its scene's, else its song's; and straight where its track or its
//! scene has no groove, whatever the others choose.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_model::objects::groove::choice::GrooveChoice;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{scene, track};
use llamatron_playback::constants::spec;
use llamatron_tests_sets::scenarios::{
    first_clip, pattern_of, song_of_pattern, swung, STEP_SIZE, SWING,
};
use llamatron_tests_sets::{test_names, track_id};

const TWO_STEPS: [Option<i64>; 2] = [Some(1), Some(1)];
/// Where the second quarter note starts when it plays late, in whole notes: half a quarter after its place.
const LATE: (i128, i128) = (3, 8);

/// Where the second of two quarter notes starts in a song that swings, its scene and its track choosing a groove.
fn second_start(on_scene: Option<GrooveChoice>, on_track: Option<GrooveChoice>) -> Rational {
    let pattern = pattern_of(&TWO_STEPS, &[]);
    let mut set = swung(song_of_pattern(pattern, TrackType::Normal, Instrument::off()));
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    song.scene_mut(0).expect("the scene").set(&scene::GROOVE, on_scene).expect("its groove");
    song.track_mut(lead).expect("the track").set(&track::GROOVE, on_track).expect("its groove");
    let (notes, _) = timed_events(&first_clip(&set, test_names::LEAD)).expect("the clip's notes");
    notes[1].start
}

#[test]
fn a_scene_or_a_track_with_no_groove_plays_straight_whatever_else_chooses_one() {
    let swing = || Some(GrooveChoice::Named(SWING.to_string()));
    let no_groove = || Some(GrooveChoice::Without);
    let straight = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let late = Rational::new(LATE.0, LATE.1);
    for (name, on_scene, on_track, start) in [
        ("neither chooses, so the song's", None, None, late),
        ("no groove on the scene", no_groove(), None, straight),
        ("no groove on the scene, a groove on the track", no_groove(), swing(), straight),
        ("no groove on the track", None, no_groove(), straight),
        ("a groove on the scene, no groove on the track", swing(), no_groove(), straight),
    ] {
        assert_eq!(second_start(on_scene, on_track), start, "{name}");
    }
}
