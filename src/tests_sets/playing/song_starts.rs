// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The start of a song whose plugins are loading, the test plugins in place of ones installed: every way to start it
//! waits until they have loaded and then plays from the beginning, Stop ends the waiting, and a plugin that cannot load
//! does not prevent the start.

use std::time::{Duration, Instant};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_midi::NOTE_ON;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{PLUGIN, SOUND_ENGINE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::launches::Playback;
use llamatron_playback::plugins::{find_plugins_in, song_effects, song_plugins, PluginFollower};
use llamatron_playback::realtime::player::ClipLaunch;
use llamatron_test_plugins::{test_folder, STARTING_LEVEL};
use llamatron_tests_sets::scenarios::{add_playing_track, pattern_of};
use llamatron_tests_sets::test_names;

use super::plugin_effects::{song_through, test_effect};
use super::plugin_tracks::plugin_song;

/// How long a plugin may take to load, and how often what plays is planned meanwhile.
const LOAD_DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);
/// The delay the test plugins report, in samples, and the submixer the plugin effect's track plays into.
const NO_DELAY: u32 = 0;
const SUBMIXER: i64 = 1;
/// The name of a plugin whose folder has no plugin in it, as a damaged one would, and that folder; and the name of a
/// plugin that is not installed.
const DAMAGED: &str = "Damaged Synth";
const DAMAGED_FOLDER: &str = "Damaged Synth.vst3";
const NOT_INSTALLED: &str = "Absent Synth";

/// A way to start a song.
type Start = fn(&mut Playback, &Document) -> Result<String, Refused>;

/// The track of a document's song that plays through its plugin.
fn track(document: &Document) -> TrackId {
    document.song().track_ids()[0]
}

/// Every way to start a song, by what a person asks for.
const STARTS: [(&str, Start); 5] = [
    ("Play from a scene", |playback, document| playback.play_from_scene(document, 0)),
    ("Play of a clip", |playback, document| playback.play_clip(document, 0, track(document))),
    ("Listen of a clip", |playback, document| {
        playback.listen_to_clip(document, 0, track(document))
    }),
    ("Loop of a scene", |playback, document| {
        let launch = ClipLaunch { scene: 0, tracks: vec![track(document)], forever: true };
        playback.loop_clips(document, launch, "")
    }),
    ("Loop of the song", |playback, document| playback.loop_song(document)),
];

/// A song whose first track plays through a plugin synth and whose second plays a built-in one.
fn song_with_plugin_synth() -> Setlist {
    let mut set = plugin_song(NO_DELAY);
    let song = set.song_names()[0].to_string();
    let track = add_playing_track(&mut set, test_names::BASS, pattern_of(&[Some(1)], &[]));
    let key = InstrumentOwner { song: &song, track }.key();
    set.change_instrument(&key, |held| held.set(&SOUND_ENGINE, Some(SoundEngine::Synth)))
        .expect("the instrument takes the engine");
    set
}

/// What makes a song that plays through a plugin, its plugin found as the one installed.
type MakeSong = fn() -> Setlist;

/// A song with a plugin synth, and one whose track's sound passes through a plugin effect.
const PLUGIN_SONGS: [(&str, MakeSong); 2] = [
    ("a plugin synth", song_with_plugin_synth),
    ("a plugin effect", || {
        song_through(vec![test_effect(NO_DELAY, STARTING_LEVEL, None)], SUBMIXER)
    }),
];

/// Whether the song plays within the time a plugin may take to load, what plays planned as between inputs.
fn plays_in_time(playback: &mut Playback, document: &Document) -> bool {
    let began = Instant::now();
    while !playback.transport().is_playing() && began.elapsed() < LOAD_DEADLINE {
        std::thread::sleep(TICK);
        playback.tick(document);
    }
    playback.transport().is_playing()
}

/// The place in the song of the first note the song's engine was sent.
fn first_note(playback: &Playback) -> Option<Rational> {
    let sent = playback.transport().sent_events();
    let mut notes = sent.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    notes.next().map(|event| event.whole)
}

/// Started by any way while its plugin loads, a song plays nothing until the plugin has loaded, then plays from its
/// beginning; it counts as playing meanwhile, so that Stop can be pressed.
#[test]
fn a_song_started_any_way_waits_for_its_plugin_and_then_plays_from_its_beginning() {
    for (way, start) in STARTS {
        for (kind, song) in PLUGIN_SONGS {
            let document = Document::new(song(), None);
            let mut playback = Playback::default();
            start(&mut playback, &document).expect("the song starts");
            check_waits_and_plays(&mut playback, &document, &format!("{way} with {kind}"));
        }
    }
}

/// Check that a song just started waits for its plugin, and then plays from its beginning.
fn check_waits_and_plays(playback: &mut Playback, document: &Document, start: &str) {
    assert!(playback.is_playing(), "{start} is under way");
    assert_eq!(first_note(playback), None, "{start} waits");
    assert!(plays_in_time(playback, document), "{start} plays");
    assert!(has_loaded(playback, document), "{start} starts once it has loaded");
    assert_eq!(first_note(playback), Some(Rational::ZERO), "{start}");
}

/// Whether every plugin of a document's song has loaded.
fn has_loaded(playback: &Playback, document: &Document) -> bool {
    let mut plugins = song_plugins(document).into_iter().chain(song_effects(document));
    plugins.all(|plugin| playback.is_plugin_loaded(plugin.place))
}

/// Stop while the song waits for its plugin ends the waiting: once the plugin has loaded the song does not play.
#[test]
fn stop_ends_the_waiting_for_a_plugin() {
    for (kind, song) in PLUGIN_SONGS {
        let document = Document::new(song(), None);
        let mut playback = Playback::default();
        playback.play_from_scene(&document, 0).expect("the song starts");
        playback.stop();
        assert!(!playback.is_playing(), "{kind}: stopped");
        let began = Instant::now();
        while !has_loaded(&playback, &document) {
            assert!(began.elapsed() < LOAD_DEADLINE, "{kind} loads");
            std::thread::sleep(TICK);
            playback.tick(&document);
        }
        playback.tick(&document);
        assert!(!playback.is_playing(), "{kind}: still stopped once it has loaded");
    }
}

/// How long after its loading began a plugin that has not answered is waited for no longer.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// A plugin that never answers does not make the song wait without end.
#[test]
fn a_song_waits_at_most_thirty_seconds_for_a_plugin_that_does_not_answer() {
    let document = Document::new(song_with_plugin_synth(), None);
    let mut plugins = PluginFollower::default();
    let before = Instant::now();
    plugins.follow(&document);
    let after = Instant::now();
    assert!(plugins.is_song_loading(before + LONGEST_WAIT - TICK), "waited for until then");
    assert!(!plugins.is_song_loading(after + LONGEST_WAIT), "no longer");
}

/// A song on a plugin that is damaged, and one on a plugin that is not installed, start without it.
#[test]
fn a_song_starts_without_a_plugin_that_cannot_load() {
    for name in [DAMAGED, NOT_INSTALLED] {
        let mut set = song_with_plugin_synth();
        let folder = test_folder();
        std::fs::create_dir_all(folder.join(DAMAGED_FOLDER)).expect("the damaged plugin's folder");
        find_plugins_in(vec![folder]);
        let song = set.song_names()[0].to_string();
        let track = set.song(&song).expect("the song").track_ids()[0];
        let key = InstrumentOwner { song: &song, track }.key();
        set.change_instrument(&key, |held| held.set(&PLUGIN, Some(name.to_string())))
            .expect("the instrument takes the plugin's name");
        let document = Document::new(set, None);
        let mut playback = Playback::default();
        playback.play_from_scene(&document, 0).expect("the song starts");
        assert!(plays_in_time(&mut playback, &document), "{name}: the song plays");
    }
}
