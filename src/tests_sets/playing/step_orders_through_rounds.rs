// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Step order through several rounds of its scene, repeated or looping: alternate and pendulum go on each
//! round from where the round before ended, until the scene is launched again.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::choices::step_order::StepOrder;
use llamatron_model::objects::clip::LOOP;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::STEP_ORDER;
use llamatron_model::objects::scene::REPEAT;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::player::Player;
use llamatron_tests_sets::scenarios::{pattern_of, player_of, song_of_pattern, NoteRecorder};
use llamatron_tests_sets::{test_names, track_id};

const STEPS: usize = 4;
const ROUNDS: usize = 4;
const SCENE: usize = 0;
/// The degree of each step, and the note it plays in C major.
const DEGREES: [Option<i64>; STEPS] = [Some(1), Some(2), Some(3), Some(4)];
const NOTES: [i64; STEPS] = [60, 62, 64, 65];

/// Each order, with the steps that each round plays.
const ORDERS: [(StepOrder, [[usize; STEPS]; ROUNDS]); 2] = [
    (StepOrder::Alternate, [[0, 1, 2, 3], [3, 2, 1, 0], [0, 1, 2, 3], [3, 2, 1, 0]]),
    (StepOrder::Pendulum, [[0, 1, 2, 3], [2, 1, 0, 1], [2, 3, 2, 1], [0, 1, 2, 3]]),
];

/// The player's clock is stepped a hundredth of a second at a time, for as long as four rounds of two seconds last.
const TICK_SECONDS: f64 = 0.01;
const TICKS: usize = 800;

/// The notes that the first four rounds of the scene play, launched now.
fn launched_rounds(player: &mut Player) -> Vec<i64> {
    let mut recorder = NoteRecorder::default();
    player.play_scene(&mut recorder, 0.0, SCENE);
    for tick in 0..TICKS {
        player.tick(&mut recorder, tick as f64 * TICK_SECONDS);
    }
    player.stop_all(&mut recorder);
    recorder.notes.iter().map(|(pitch, ..)| *pitch).take(ROUNDS * STEPS).collect()
}

/// A song whose one scene plays a pattern of four steps in an order.
fn song_in_order(order: StepOrder) -> Setlist {
    let mut pattern = pattern_of(&DEGREES, &[]);
    pattern.set(&STEP_ORDER, Some(order)).expect("an order it takes");
    song_of_pattern(pattern, TrackType::Normal, Instrument::starting(TrackType::Normal))
}

/// The song with its scene repeated for every round.
fn repeating(mut set: Setlist) -> Setlist {
    let song = set.song_mut(spec::SONG).expect("the song");
    let scene = song.scene_mut(SCENE).expect("the scene");
    scene.set(&REPEAT, Some(ROUNDS as i64)).expect("a repeat");
    set
}

/// The song with its clip looping, so that its scene goes round.
fn looping(mut set: Setlist) -> Setlist {
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scene_mut(SCENE).and_then(|scene| scene.clip_slot_mut(lead));
    clip.expect("the clip").set(&LOOP, Some(true)).expect("a loop");
    set
}

#[test]
fn a_step_order_goes_on_through_the_rounds_of_a_scene_until_it_is_launched_again() {
    for (order, rounds) in ORDERS {
        let expected: Vec<i64> = rounds.iter().flatten().map(|step| NOTES[*step]).collect();
        let song = song_in_order(order);
        for set in [repeating(song.clone()), looping(song)] {
            let mut player = player_of(set);
            assert_eq!(launched_rounds(&mut player), expected, "{order:?}");
            assert_eq!(launched_rounds(&mut player), expected, "{order:?} launched again");
        }
    }
}
