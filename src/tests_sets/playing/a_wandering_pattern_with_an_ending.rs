// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip that lists a brownian pattern with a count of 3 and then a forward one wanders through the first for three
//! passes and ends with the second in order, as each pattern plays in its own Step order.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::step_order::StepOrder;
use llamatron_model::objects::clip::clip_pattern::{ClipPattern, COUNT};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::STEP_ORDER;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::scenarios::{first_clip, heard_chords, pattern_of, song_of_pattern};
use llamatron_tests_sets::{test_names, track_id};

const STEPS: usize = 4;
const WANDERING_PASSES: usize = 3;
/// The degrees of the wandering pattern and of the ending, and the notes each step plays in C major.
const WANDERING_DEGREES: [Option<i64>; STEPS] = [Some(8), Some(9), Some(10), Some(11)];
const WANDERING_NOTES: [i64; STEPS] = [72, 74, 76, 77];
const ENDING_DEGREES: [Option<i64>; STEPS] = [Some(1), Some(2), Some(3), Some(4)];
const ENDING_NOTES: [i64; STEPS] = [60, 62, 64, 65];
/// A step and the one after it.
const PAIR: usize = 2;

#[test]
fn a_brownian_pattern_with_a_count_of_three_wanders_and_a_forward_one_after_it_ends_in_order() {
    let mut wandering = pattern_of(&WANDERING_DEGREES, &[]);
    wandering.set(&STEP_ORDER, Some(StepOrder::Brownian)).expect("an order it takes");
    let mut set = song_of_pattern(wandering, TrackType::Normal, Instrument::off());
    let ending = Item::Pattern(pattern_of(&ENDING_DEGREES, &[]));
    set.add_item(SetSectionWords::PATTERNS, test_names::AFTER, ending).expect("the ending");
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(lead)).expect("the clip");
    let mut wandering = ClipPattern::new(test_names::LEAD).expect("a pattern's name");
    wandering.set(&COUNT, Some(WANDERING_PASSES as i64)).expect("a count it takes");
    let ending = ClipPattern::new(test_names::AFTER).expect("a pattern's name");
    clip.set_patterns(Some(vec![wandering, ending])).expect("patterns of one kind");

    let heard = heard_chords(&first_clip(&set, test_names::LEAD));
    let notes: Vec<i64> = heard.into_iter().flat_map(|(_, pitches)| pitches).collect();
    let (wandered, ended) = notes.split_at(WANDERING_PASSES * STEPS);
    assert_eq!(ended, ENDING_NOTES);
    let place = |note: &i64| WANDERING_NOTES.iter().position(|each| each == note);
    let walked: Vec<usize> = wandered.iter().filter_map(place).collect();
    assert_eq!(walked.len(), WANDERING_PASSES * STEPS, "{wandered:?}");
    for pair in walked.windows(PAIR) {
        let moved = (pair[1] + STEPS - pair[0]) % STEPS;
        assert!([0, 1, STEPS - 1].contains(&moved), "a step on, back or again: {walked:?}");
    }
    let forward: Vec<usize> = (0..STEPS).cycle().take(walked.len()).collect();
    assert_ne!(walked, forward, "it wanders");
}
