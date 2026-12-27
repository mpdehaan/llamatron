// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene deleted while it plays stops at once, however it was started and whatever the song's Live response says,
//! and what plays from another scene plays on.

use core::time::Duration;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_document::testing::fixtures::empty_set;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::file::constants::file_format::{LiveResponsivenessWords, SetSectionWords};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::song::LIVE_RESPONSIVENESS;

use crate::launches::Playback;
use crate::realtime::player::ClipLaunch;
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::TimelineEvent;
use crate::realtime::transport::LIVE_SETTLE;

/// The scene that is deleted, the one before it, and how many bars each lasts, two seconds a bar.
const DELETED: usize = 1;
const OTHER: usize = 0;
const SCENE_BARS: i64 = 4;
/// How far the clock moves between two ticks, and the ticks from a scene's start into its first bar, from there to past
/// the next bar, and over longer than a scene.
const CLOCK_STEP: Duration = Duration::from_millis(100);
const INTO_THE_BAR: usize = 3;
const PAST_THE_BAR: usize = 20;
const PAST_A_SCENE: usize = 100;
/// Every Live response a song can have, by its word.
const RESPONSES: [&str; 3] = [
    LiveResponsivenessWords::NEXT_BAR,
    LiveResponsivenessWords::CLIP_RESTART,
    LiveResponsivenessWords::ASAP,
];

/// A song that plays on a clock moved on by hand.
struct PlayingSong {
    document: Document,
    playback: Playback,
    clock: TestClock,
}

impl PlayingSong {
    /// A new set's song with a Live response, its tune on two tracks in each of three scenes of four bars, nothing
    /// playing yet.
    fn new(response: &str) -> PlayingSong {
        let mut document = empty_set();
        let changed = document.change_whole_set(|scope, _| {
            let song = scope.song().expect("the song");
            song.set(&LIVE_RESPONSIVENESS, ClosedSet::from_word(response))?;
            let tune = song.track_ids()[0];
            let clip = song.scene_mut(OTHER).and_then(|scene| scene.clip_slot_mut(tune));
            clip.expect("the tune's clip").set_repeat(Some(SCENE_BARS))?;
            song.copy_track(tune, "");
            song.copy_scene(OTHER, "");
            song.copy_scene(DELETED, "");
            Ok::<(), ValueError>(())
        });
        changed.expect("the song takes the changes");
        let clock = TestClock::default();
        let mut playback = Playback::default();
        playback.use_test_clock(&clock);
        PlayingSong { document, playback, clock }
    }

    /// Start something, which can play.
    fn start(&mut self, start: Start) {
        start(&mut self.playback, &self.document).expect("it plays");
    }

    /// Move the clock on by so many steps, what plays planned at each.
    fn play_on(&mut self, steps: usize) {
        for _ in 0..steps {
            self.clock.advance(CLOCK_STEP);
            self.playback.tick(&self.document);
        }
    }

    /// Play until a scene plays, and on into its first bar.
    fn play_into(&mut self, scene: usize) {
        let mut waited = 0;
        while !self.playback.transport().playing_scenes().contains(&scene) {
            assert!(waited < PAST_A_SCENE, "scene {scene} plays");
            self.play_on(1);
            waited += 1;
        }
        self.play_on(INTO_THE_BAR);
    }

    /// Delete a scene, as a person's Delete does.
    fn delete_scene(&mut self, index: usize) {
        let scene = ListedItem::Scene(self.document.song().scenes()[index].id());
        let deleted = self.document.change_whole_set(|scope, _| scene.delete(scope));
        deleted.expect("the scene is deleted");
    }

    /// Tick once the set has stayed unchanged for the settle.
    fn settle(&mut self) {
        self.playback.tick(&self.document);
        std::thread::sleep(LIVE_SETTLE);
        self.playback.tick(&self.document);
    }

    /// The events still to come.
    fn events_to_come(&self) -> Vec<TimelineEvent> {
        let now = self.clock.seconds();
        let sent = self.playback.transport().sent_events();
        sent.iter().filter(|event| event.seconds > now).cloned().collect()
    }
}

/// A way to start what plays.
type Start = fn(&mut Playback, &Document) -> Result<String, Refused>;

/// The first and the second track of a document's song, each with a clip in every scene.
fn first_track(document: &Document) -> TrackId {
    document.song().track_ids()[0]
}

fn second_track(document: &Document) -> TrackId {
    document.song().track_ids()[1]
}

/// Loop the deleted scene's clips on some tracks.
fn loop_clips(
    playback: &mut Playback,
    document: &Document,
    tracks: Vec<TrackId>,
) -> Result<String, Refused> {
    playback.loop_clips(document, ClipLaunch { scene: DELETED, tracks, forever: true }, "")
}

/// Every way the deleted scene can have come to play, by what a person started.
const STARTS: [(&str, Start); 6] = [
    ("the scene", |playback, document| playback.play_from_scene(document, DELETED)),
    ("one clip alone", |playback, document| {
        playback.play_clip(document, DELETED, first_track(document))
    }),
    ("one clip looped", |playback, document| {
        loop_clips(playback, document, vec![first_track(document)])
    }),
    ("the scene looped", |playback, document| {
        loop_clips(playback, document, document.song().track_ids())
    }),
    ("the song", |playback, document| playback.play_from_scene(document, OTHER)),
    ("the song looped", |playback, document| playback.loop_song(document)),
];

/// A scene deleted while it plays stops at the next tick, nothing of it still to come, however it was started and
/// whatever Live response says.
#[test]
fn a_scene_deleted_while_it_plays_stops_at_once_however_it_was_started() {
    for (way, start) in STARTS {
        for response in RESPONSES {
            let mut song = PlayingSong::new(response);
            song.start(start);
            song.play_into(DELETED);
            assert!(!song.events_to_come().is_empty(), "{way}, {response}: it plays");
            song.delete_scene(DELETED);
            song.playback.tick(&song.document);
            assert_eq!(song.events_to_come(), [], "{way}, {response}: nothing is to come");
            assert!(!song.playback.is_playing(), "{way}, {response}: it stops");
        }
    }
}

/// A clip of another scene that plays beside a scene deleted plays on, with the notes it had to come.
#[test]
fn what_plays_from_another_scene_plays_on_as_a_playing_scene_is_deleted() {
    for response in RESPONSES {
        let mut song = PlayingSong::new(response);
        song.start(|playback, document| playback.play_clip(document, OTHER, first_track(document)));
        song.play_into(OTHER);
        song.start(|playback, document| {
            playback.play_clip(document, DELETED, second_track(document))
        });
        song.play_into(DELETED);
        let to_come_of_other = |song: &PlayingSong| {
            let mut events = song.events_to_come();
            events.retain(|event| event.tag.scene == OTHER);
            events
        };
        let before = to_come_of_other(&song);
        assert!(!before.is_empty(), "{response}: it has notes to come");
        song.delete_scene(DELETED);
        song.settle();
        assert_eq!(song.events_to_come(), before, "{response}: the other's notes alone");
        song.play_on(PAST_THE_BAR);
        let track = first_track(&song.document);
        let transport = song.playback.transport();
        assert!(transport.is_clip_playing(OTHER, track), "{response}: it plays on");
    }
}

/// A scene launched to start at the next bar and deleted before it never starts, and the one that plays plays on.
#[test]
fn a_scene_deleted_before_its_bar_never_starts() {
    let mut song = PlayingSong::new(LiveResponsivenessWords::NEXT_BAR);
    song.start(|playback, document| playback.play_from_scene(document, OTHER));
    song.play_into(OTHER);
    song.start(|playback, document| playback.play_from_scene(document, DELETED));
    song.delete_scene(DELETED);
    song.playback.tick(&song.document);
    assert_eq!(song.playback.transport().queued_to_start(), [], "nothing is to start");
    song.play_on(PAST_THE_BAR);
    assert_eq!(song.playback.transport().playing_scenes(), [OTHER]);
}

/// A clip launched right after the scene that plays is deleted, before the next tick, starts at once, nothing of the
/// deleted scene sounding with it.
#[test]
fn a_clip_launched_right_after_the_playing_scene_is_deleted_plays_alone() {
    let mut song = PlayingSong::new(LiveResponsivenessWords::NEXT_BAR);
    song.start(|playback, document| playback.play_clip(document, DELETED, second_track(document)));
    song.play_into(DELETED);
    song.delete_scene(DELETED);
    song.start(|playback, document| playback.play_clip(document, OTHER, first_track(document)));
    let track = first_track(&song.document);
    let to_come = song.events_to_come();
    assert!(!to_come.is_empty(), "the clip starts at once");
    assert!(to_come.iter().all(|event| event.tag.track == track), "it plays alone");
}

/// A playing scene deleted from a song that cannot be played as it is now, its scales gone, stops all the same, and
/// does not start again.
#[test]
fn a_playing_scene_deleted_from_a_song_that_cannot_be_played_stops() {
    let mut song = PlayingSong::new(LiveResponsivenessWords::NEXT_BAR);
    song.start(|playback, document| playback.play_from_scene(document, DELETED));
    song.play_into(DELETED);
    let scales = song.document.setlist().names_of(SetSectionWords::SCALES);
    song.document.change_set(|set| {
        for scale in &scales {
            set.remove_item(SetSectionWords::SCALES, scale).expect("a scale of the set");
        }
    });
    song.settle();
    assert!(song.playback.is_playing(), "the scene plays on, the edit not heard");
    song.delete_scene(DELETED);
    song.settle();
    song.play_on(PAST_A_SCENE);
    assert_eq!(song.events_to_come(), []);
    assert!(!song.playback.is_playing());
}
