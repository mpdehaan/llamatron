// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene with no clips. In the files a DAW opens, the MIDI file, the General MIDI file and each stem give it a bar,
//! so that the scene after it starts a bar after the scene before it ends, while a scene with clips lasts as long as
//! its longest clip. Played in real time, it stops playback: nothing of the scenes after it is sent, whether the song
//! reaches it or it is launched by hand.
#![expect(clippy::expect_used, reason = "a test's helpers fail as the test does")]

use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::units::QUARTERS_A_WHOLE_NOTE;
use llamatron_exporters::midi::{song_file, song_seconds, stems, timed_track, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_math::rational::Rational;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{scenario, spec};
use llamatron_tracker::document::Document;
use llamatron_tracker::playback::realtime::player::{Player, Sender};
use llamatron_tracker::playback::realtime::score::Score;
use llamatron_tracker::playback::realtime::timeline::{ClipTag, Playing};
use llamatron_tracker::playback::realtime::transport::routes;

const SEED: i64 = 7;
/// The scenario's tune lasts two quarter notes, and a bar four.
const TUNE_QUARTERS: i128 = 2;
const BAR_QUARTERS: i128 = 4;
/// At the scenario's 120 quarter notes a minute, the scene after the empty one starts three seconds in, after the
/// tune's two quarter notes and the bar, and the song lasts four.
const SECOND_TUNE_SECONDS: f64 = 3.0;
const SONG_SECONDS: f64 = 4.0;

/// The scenario's set: a tune, a scene with no clips, and the tune again.
const TUNE_AROUND_AN_EMPTY_SCENE: &str = "empty_scene_between.yml";
/// The same with a bass looping the tune beside the lead in the first scene.
const LOOPING_ABOVE_AN_EMPTY_SCENE: &str = "looping_above_an_empty_scene.yml";

/// A scenario's set, by its file among the tests' data.
fn scenario_set(file: &str) -> Setlist {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let path = folder.join(file);
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    Setlist::read_text(&text).expect("the scenario's set is valid")
}

/// The scenario's song, rendered.
fn tune_around_an_empty_scene() -> Grid {
    let setlist = scenario_set(TUNE_AROUND_AN_EMPTY_SCENE);
    let song = setlist.song(spec::SONG).expect("the song");
    SongRealizer::new(&setlist, song, Some(SEED))
        .render()
        .expect("the song renders")
}

/// A count of quarter notes as a share of a whole note.
fn quarters(count: i128) -> Rational {
    Rational::new(count, QUARTERS_A_WHOLE_NOTE)
}

/// Where the lead's notes start in a MIDI file, in whole notes from the file's start.
fn lead_starts(bytes: &[u8]) -> Vec<Rational> {
    let contents = read_midi(bytes).expect("the file reads back");
    let lead = contents
        .parts
        .iter()
        .find(|part| part.name == scenario::LEAD)
        .expect("the lead's part");
    lead.notes.iter().map(|note| note.start).collect()
}

/// Where the tune's two notes start in each scene that plays it: the first scene from the file's start, and the
/// third after the first scene's own length and the empty scene's bar.
fn starts_a_bar_apart() -> Vec<Rational> {
    let after = quarters(TUNE_QUARTERS + BAR_QUARTERS);
    vec![Rational::ZERO, quarters(1), after, after + quarters(1)]
}

#[test]
fn the_midi_files_give_a_scene_with_no_clips_a_bar() {
    let grid = tune_around_an_empty_scene();
    for kind in [SongFileKind::Plain, SongFileKind::GeneralMidi] {
        let (name, bytes) = song_file(&grid, spec::SONG, kind).expect("the file writes");
        assert_eq!(lead_starts(&bytes), starts_a_bar_apart(), "{name}");
    }
}

#[test]
fn each_stem_gives_a_scene_with_no_clips_a_bar() {
    let grid = tune_around_an_empty_scene();
    let files = stems(&grid, spec::SONG).expect("the stems write");
    assert!(!files.is_empty());
    for (name, bytes) in files {
        assert_eq!(lead_starts(&bytes), starts_a_bar_apart(), "{name}");
    }
}

#[test]
fn the_wav_export_times_a_scene_with_no_clips_as_a_bar() {
    let grid = tune_around_an_empty_scene();
    let lead = timed_track(&grid, scenario::LEAD).expect("the track is timed");
    let scene_starts = lead.expect("the lead is a track").scene_starts;
    assert_eq!(scene_starts, [0.0, SECOND_TUNE_SECONDS]);
    assert_eq!(song_seconds(&grid), Ok(SONG_SECONDS));
}

/// The places of the scenario's scenes in its song: the scene with no clips, and the scene after it.
const EMPTY_SCENE: usize = 1;
const SCENE_AFTER: usize = 2;
/// The player's clock is stepped a hundredth of a second at a time, for longer than the whole song would last.
const TICK_SECONDS: f64 = 0.01;
const TICKS: usize = 800;
/// A moment while the first scene's tune still plays.
const DURING_THE_FIRST_SCENE: f64 = 0.25;

/// A sender that keeps the scene of every event it is handed, and counts nothing else.
#[derive(Default)]
struct ScenesSent {
    scenes: Vec<usize>,
}

impl Sender for ScenesSent {
    fn add(&mut self, events: Vec<Playing>) {
        self.scenes
            .extend(events.iter().map(|event| event.tag.scene));
    }

    fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

    fn stop_tag(&mut self, _tag: &ClipTag) {}

    fn stop_all(&mut self) {}
}

/// A player of a scenario's song, sending straight away.
fn scenario_player(file: &str) -> Player {
    let document = Document::new(scenario_set(file), None);
    let score = Score::new(
        document.setlist(),
        document.song(),
        &routes(&document, &[]),
        Some(SEED),
    );
    let no_lead = 0.0;
    Player::new(score.expect("the song renders"), no_lead)
}

/// Step the player's clock from a moment on, and return the moment it reached.
fn run(player: &mut Player, sender: &mut ScenesSent, from: f64) -> f64 {
    let mut now = from;
    for _ in 0..TICKS {
        now += TICK_SECONDS;
        player.tick(sender, now);
    }
    now
}

#[test]
fn the_song_played_stops_where_it_reaches_a_scene_with_no_clips() {
    let mut player = scenario_player(TUNE_AROUND_AN_EMPTY_SCENE);
    let mut sender = ScenesSent::default();
    let start = 0.0;
    player.play_song(&mut sender, start);
    let now = run(&mut player, &mut sender, start);
    assert!(!sender.scenes.is_empty(), "the first scene plays");
    assert!(!sender.scenes.contains(&SCENE_AFTER), "{:?}", sender.scenes);
    assert!(!player.is_playing(now));
}

#[test]
fn a_clip_looping_above_a_scene_with_no_clips_stops_with_the_song() {
    let mut player = scenario_player(LOOPING_ABOVE_AN_EMPTY_SCENE);
    let mut sender = ScenesSent::default();
    let start = 0.0;
    player.play_song(&mut sender, start);
    let now = run(&mut player, &mut sender, start);
    assert!(!sender.scenes.contains(&SCENE_AFTER), "{:?}", sender.scenes);
    assert!(!player.is_playing(now));
}

#[test]
fn a_scene_with_no_clips_launched_by_hand_stops_what_plays() {
    let mut player = scenario_player(TUNE_AROUND_AN_EMPTY_SCENE);
    let mut sender = ScenesSent::default();
    let start = 0.0;
    player.play_song(&mut sender, start);
    player.tick(&mut sender, DURING_THE_FIRST_SCENE);
    player.play_scene(&mut sender, DURING_THE_FIRST_SCENE, EMPTY_SCENE);
    let now = run(&mut player, &mut sender, DURING_THE_FIRST_SCENE);
    assert!(!sender.scenes.contains(&SCENE_AFTER), "{:?}", sender.scenes);
    assert!(!player.is_playing(now));
}
