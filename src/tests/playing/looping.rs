// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's Loop on the song: the song plays from its first scene again each time it ends, until it is stopped or
//! played as usual.

use llamatron_tests::{read_set, RENDER_SEED};
use llamatron_tracker::document::Document;
use llamatron_tracker::playback::realtime::player::{Player, Sender};
use llamatron_tracker::playback::realtime::score::PlayableSong;
use llamatron_tracker::playback::realtime::timeline::{ClipTag, TimelineEvent};
use llamatron_tracker::playback::realtime::transport::routes;
/// The scenario's set: one pattern, played by the same track in two scenes of one song, which lasts two seconds.
const SCENARIO: &str = "playing/a_pattern_in_two_scenes.yml";
const FIRST_SCENE: usize = 0;
/// The player's clock is stepped a hundredth of a second at a time, for four times as long as the song lasts.
const TICK_SECONDS: f64 = 0.01;
const TICKS: usize = 800;

/// A sender that keeps the scene of every event it is handed.
#[derive(Default)]
struct LoopSceneRecorder {
    scenes: Vec<usize>,
}

impl LoopSceneRecorder {
    fn first_scene_events(&self) -> usize {
        self.scenes.iter().filter(|scene| **scene == FIRST_SCENE).count()
    }
}

impl Sender for LoopSceneRecorder {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        self.scenes.extend(events.iter().map(|event| event.tag.scene));
    }

    fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

    fn stop_tag(&mut self, _tag: &ClipTag) {}

    fn stop_all(&mut self) {}
}

fn scenario_player() -> Player {
    let document = Document::new(read_set(SCENARIO), None);
    let score = PlayableSong::new(
        document.setlist(),
        document.song(),
        &routes(&document),
        Some(RENDER_SEED),
    );
    let no_lead = 0.0;
    Player::new(score.expect("the song renders"), no_lead)
}

/// Step the player's clock from a moment on, and return the moment it reached.
fn run(player: &mut Player, sender: &mut LoopSceneRecorder, from: f64) -> f64 {
    let mut now = from;
    for _ in 0..TICKS {
        now += TICK_SECONDS;
        player.tick(sender, now);
    }
    now
}

#[test]
fn a_looping_song_starts_again_each_time_it_ends_until_it_is_stopped() {
    let start = 0.0;
    let mut once = scenario_player();
    let mut played_once = LoopSceneRecorder::default();
    once.play_song(&mut played_once, start);
    let ended = run(&mut once, &mut played_once, start);
    assert!(!once.is_playing(ended), "played as usual, the song ends");
    let mut looping = scenario_player();
    let mut looped = LoopSceneRecorder::default();
    looping.loop_song(&mut looped, start);
    let still = run(&mut looping, &mut looped, start);
    assert!(looping.is_playing(still), "looping, the song goes on");
    let laps = 2;
    assert!(
        looped.first_scene_events() >= laps * played_once.first_scene_events(),
        "the first scene plays again: {} against {}",
        looped.first_scene_events(),
        played_once.first_scene_events()
    );
    looping.stop_all(&mut looped);
    assert!(!looping.is_playing(still));
}

#[test]
fn a_song_played_as_usual_after_a_loop_ends_as_usual() {
    let start = 0.0;
    let mut player = scenario_player();
    let mut sender = LoopSceneRecorder::default();
    player.loop_song(&mut sender, start);
    player.play_scene(&mut sender, start, FIRST_SCENE);
    let ended = run(&mut player, &mut sender, start);
    assert!(!player.is_playing(ended));
}
