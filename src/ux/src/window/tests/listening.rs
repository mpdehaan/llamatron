// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which track's instrument a pattern is heard through, as a person hears it: by Listen, by a note put on its roll and
//! by H on a kit's voice; a pattern only one track plays, opened from the sidebar, through that track's, and a pattern
//! opened through a track's clip through that track's, though other tracks play it too (the user: "you should always
//! use the track instrument if a pattern is only in one track or is opened through that track").
//!
//! Each scenario leaves one track that can sound, a built-in synth's, and makes every other track's instrument an
//! external MIDI device's that this computer does not list, which refuses to play: what is heard was heard through the
//! one track left.

use llamatron_core::editing::value_error::ValueError;
use llamatron_document::testing::test_names::{NOWHERE, OTHER};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, DEVICE, SOUND_ENGINE};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::uses::tracks_naming_in;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::input::key::Key;

use super::*;
use crate::testing::click_sidebar_row;

/// The keys these tests press, each by what it does here.
const PUT_NOTE_KEY: Key = Key::Space;
const ERASE_KEY: Key = Key::Backspace;
const HEAR_VOICE_KEY: Key = Key::Character('h');
const JUMP_KEY: Key = Key::Character('j');

/// A pattern of a kind that only one track of the tests' set plays, that track, and a scene where it plays it.
struct UiPlayedPattern {
    window: UiWindow,
    pattern: String,
    track: TrackId,
    scene: SceneId,
}

/// The tests' set, a pattern of a kind that only one track plays.
fn played_by_one_track(kind: TrackType) -> UiPlayedPattern {
    let window = test_window();
    let song = window.session.document.song();
    let tracks_playing = |pattern: &str| -> Vec<(TrackId, SceneId)> {
        let scene_of = |track: TrackId| {
            let plays = |scene: &&Scene| {
                tracks_naming_in(scene, SetSectionWords::PATTERNS, pattern).contains(&track)
            };
            song.scenes().iter().find(plays).map(|scene| (track, scene.id()))
        };
        song.shown_tracks().into_iter().filter_map(|track| scene_of(track.id())).collect()
    };
    let names = window.session.document.setlist().names_of(SetSectionWords::PATTERNS);
    let found = names.into_iter().find_map(|pattern| match tracks_playing(&pattern).as_slice() {
        [(track, scene)] if song.track_type(*track) == kind => Some((pattern, *track, *scene)),
        _ => None,
    });
    let (pattern, track, scene) = found.expect("the tests' set has a pattern one track plays");
    UiPlayedPattern { window, pattern, track, scene }
}

/// An instrument made an external MIDI device's that this computer does not list, so that it refuses to play.
fn play_through_a_missing_device(instrument: &mut Instrument) -> Result<(), ValueError> {
    instrument.set(&SOUND_ENGINE, Some(SoundEngine::Midi))?;
    instrument.set(&DEVICE, Some(NOWHERE.to_string()))
}

impl UiPlayedPattern {
    /// The track a copy of the pattern's track, made right after it, plays the pattern on, in every scene the track does.
    fn copy_track(&mut self) -> TrackId {
        let song = self.window.session.document.current_song_name().to_string();
        let mut copy = None;
        self.window.session.document.change_set(|setlist| {
            copy = setlist.song_mut(&song).and_then(|song| song.copy_track(self.track, OTHER));
        });
        copy.expect("the track is copied")
    }

    /// Every track's instrument made an external MIDI device's this computer does not list, but the one track's.
    fn sound_only_through(&mut self, sounding: TrackId) {
        let document = &mut self.window.session.document;
        let song = document.current_song_name().to_string();
        let keys: Vec<String> = document
            .song()
            .track_ids()
            .into_iter()
            .filter(|track| *track != sounding)
            .map(|track| InstrumentOwner { song: &song, track }.key())
            .collect();
        document.change_set(|setlist| {
            for key in &keys {
                let made = setlist.change_instrument(key, play_through_a_missing_device);
                made.expect("the track's instrument plays through a MIDI device");
            }
        });
    }

    /// The pattern's page opened as a person opens it from the sidebar's Patterns list, by a click on its row.
    fn open_from_sidebar(&mut self) {
        let window = &mut self.window;
        window.show_arrange();
        click_mode(window, SidebarMode::Patterns);
        click_sidebar_row(window, &self.pattern);
        assert_eq!(*window.page_address(), PageAddress::pattern(&self.pattern), "the row opens");
    }

    /// The pattern's page opened from a track's clip's page, by ENTER on the pattern's row of its list of patterns.
    fn open_from_clip(&mut self, track: TrackId) {
        let window = &mut self.window;
        window.show_arrange();
        assert!(window.open(PageAddress::Clip { track, scene: self.scene }), "the clip opens");
        let top = window.session.navigation.trail_mut().top_mut();
        top.tab = Some(PATTERNS);
        top.cursor = Some(Focus::Row(self.pattern.clone()));
        window.perform(key(Key::Enter));
        assert_eq!(*window.page_address(), PageAddress::pattern(&self.pattern), "ENTER opens it");
    }

    /// The pattern's page opened by J from a track's clip's cell on Arrange.
    fn jump_from_cell(&mut self, track: TrackId) {
        let window = &mut self.window;
        window.show_arrange();
        window.session.navigation.trail_mut().top_mut().cursor =
            Some(Focus::Clip { track, scene: self.scene });
        window.perform(key(JUMP_KEY));
        assert_eq!(*window.page_address(), PageAddress::pattern(&self.pattern), "J opens it");
    }

    /// Whether Listen on the pattern's page plays, Stop ending it.
    fn is_listen_heard(&mut self) -> bool {
        self.window.perform(choose(Command::Listen));
        let is_heard = self.window.is_playing();
        self.window.perform(choose(Command::Stop));
        is_heard
    }

    /// The keys given to the pattern's page by a click on it, as after a click on the sidebar's row.
    fn click_page(&mut self) {
        let page = UiUserInput::Region(UiRegionClick { region: KeyRegion::Page });
        self.window.perform(page);
    }

    /// Whether a note put on the pattern's roll, on a step its cursor finds empty, is heard.
    fn is_put_note_heard(&mut self) -> bool {
        self.click_page();
        let window = &mut self.window;
        let roll = tabs::ROLL;
        window.session.navigation.trail_mut().top_mut().tab = Some(roll);
        window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(roll));
        window.perform(key(Key::Down));
        let shown = window.shown_pattern().expect("the pattern's page");
        if shown.page(&window.session.document).note_place().note_under_cursor.is_some() {
            window.perform(key(ERASE_KEY));
        }
        window.perform(key(PUT_NOTE_KEY));
        let is_heard = window.is_playing();
        window.perform(choose(Command::Stop));
        is_heard
    }

    /// Whether H on the kit's voice under the cursor is heard.
    fn is_voice_heard(&mut self) -> bool {
        self.click_page();
        let window = &mut self.window;
        let kit = tabs::KIT;
        window.session.navigation.trail_mut().top_mut().tab = Some(kit);
        window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Tab(kit));
        window.perform(key(Key::Down));
        window.perform(key(HEAR_VOICE_KEY));
        let is_heard = window.is_playing();
        window.perform(choose(Command::Stop));
        is_heard
    }
}

#[test]
fn listen_on_a_pattern_one_track_plays_opened_from_the_sidebar_plays_through_that_tracks_instrument(
) {
    let mut played = played_by_one_track(TrackType::Normal);
    played.sound_only_through(played.track);
    played.open_from_sidebar();
    assert!(played.is_listen_heard(), "Listen plays through the track that plays it");
}

#[test]
fn listen_on_a_pattern_opened_from_a_tracks_clip_plays_through_that_tracks_instrument_though_others_play_it(
) {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.open_from_clip(copy);
    assert!(played.is_listen_heard(), "Listen plays through the clip's track");
    played.open_from_sidebar();
    assert!(
        !played.is_listen_heard(),
        "from the sidebar, the first track that plays it, which cannot"
    );
}

#[test]
fn listen_on_a_pattern_opened_by_j_from_a_tracks_clip_cell_plays_through_that_tracks_instrument() {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.jump_from_cell(copy);
    assert!(played.is_listen_heard(), "Listen plays through the cell's track");
}

#[test]
fn a_note_put_on_the_roll_of_a_pattern_one_track_plays_is_heard_through_that_tracks_instrument() {
    let mut played = played_by_one_track(TrackType::Normal);
    played.sound_only_through(played.track);
    played.open_from_sidebar();
    assert!(played.is_put_note_heard(), "the note is heard through the track that plays it");
}

#[test]
fn a_note_put_on_the_roll_of_a_pattern_opened_from_a_tracks_clip_is_heard_through_that_tracks_instrument(
) {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.open_from_clip(copy);
    assert!(played.is_put_note_heard(), "the note is heard through the clip's track");
}

#[test]
fn h_on_a_voice_of_a_kit_pattern_one_track_plays_is_heard_through_that_tracks_instrument() {
    let mut played = played_by_one_track(TrackType::Kit);
    played.sound_only_through(played.track);
    played.open_from_sidebar();
    assert!(played.is_voice_heard(), "the voice is heard through the track that plays it");
}

#[test]
fn h_on_a_voice_of_a_kit_pattern_opened_from_a_tracks_clip_is_heard_through_that_tracks_instrument()
{
    let mut played = played_by_one_track(TrackType::Kit);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.open_from_clip(copy);
    assert!(played.is_voice_heard(), "the voice is heard through the clip's track");
}
