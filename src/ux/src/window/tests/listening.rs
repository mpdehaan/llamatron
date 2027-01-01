// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which track's instrument a pattern is heard through, as a person hears it: by Listen, by a note put on its roll and
//! by H on a kit's voice; a pattern opened through a track's clip is heard through that track's, though other tracks
//! play it too, and with Audition notes off a note is put silently; and, through the same track, whose keyswitches the
//! box under the notes offers.
//!
//! Each scenario leaves one track that can sound, a built-in synth's, and makes every other track's instrument an
//! external MIDI device's that this computer does not list, which refuses to play: what is heard was heard through the
//! one track left.

use llamatron_core::editing::value_error::ValueError;
use llamatron_document::testing::test_names::{NOWHERE, OTHER};
use llamatron_model::file::constants::file_format::KEYSWITCH_SLOT_COUNT;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::global::midi_input::AUDITION_NOTES;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::named_keyswitch::NamedKeyswitch;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, DEVICE, SOUND_ENGINE};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::uses::tracks_naming_in;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::input::key::Key;

use super::*;
use crate::testing::click_on;
use crate::testing::constants::KEYSWITCH_NAME;
use crate::testing::patterns::tile_target;

/// The keys these tests press, each by what it does here.
const PUT_NOTE_KEY: Key = Key::Space;
const ERASE_KEY: Key = Key::Backspace;
const HEAR_VOICE_KEY: Key = Key::Character('h');
/// The note of the keyswitch these tests name.
const KEYSWITCH_NOTE: i64 = 24;

/// A pattern of a kind that only one track of the tests' set plays, that track, and a scene where it plays it.
struct UiPlayedPattern {
    window: UiWindow,
    pattern: String,
    track: TrackId,
    scene: SceneId,
}

/// The tests' set, a pattern of a kind that only one track plays; what plays runs on a test's clock that does not move,
/// so that what is heard once sounds until Stop.
fn played_by_one_track(kind: TrackType) -> UiPlayedPattern {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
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
pub(super) fn play_through_device(
    instrument: &mut Instrument,
    device: &str,
) -> Result<(), ValueError> {
    instrument.set(&SOUND_ENGINE, Some(SoundEngine::Midi))?;
    instrument.set(&DEVICE, Some(device.to_string()))
}

/// The most fields that a walk down from the tab passes before the pattern's drawing.
const MOST_FIELDS_DOWN: usize = 8;

/// The cursor moved by Down into the pattern's drawing.
fn down_into_drawing(window: &mut UiWindow) {
    for _ in 0..MOST_FIELDS_DOWN {
        if window.session.navigation.trail().top().cursor == Some(Focus::GridCell) {
            return;
        }
        window.perform(key(Key::Down));
    }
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

    /// Every track's instrument made an external MIDI device's that this computer does not list, each its own, but the one
    /// track's.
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
                let device = format!("{NOWHERE} {key}");
                let made =
                    setlist.change_instrument(key, |changed| play_through_device(changed, &device));
                made.expect("the track's instrument plays through a MIDI device");
            }
        });
    }

    /// The pattern's page opened as a person opens it from the window of the patterns, by a double click on its tile.
    fn open_from_patterns(&mut self) {
        let window = &mut self.window;
        window.show_arrange();
        window.perform(choose(Command::PatternsMode));
        let tile = tile_target(&window.subwindow(), &self.pattern).expect("the pattern has a tile");
        click_on(window, tile, UiClickCount::Double);
        assert_eq!(*window.page_address(), PageAddress::pattern(&self.pattern), "the tile opens");
    }

    /// A track's clip's page opened, whose tab Patterns shows the pattern, the first that the clip plays.
    fn open_from_clip(&mut self, track: TrackId) {
        let window = &mut self.window;
        window.show_arrange();
        assert!(window.open(PageAddress::Clip { track, scene: self.scene }), "the clip opens");
        let shown = window.shown_pattern().map(|shown| shown.name);
        assert_eq!(shown.as_ref(), Some(&self.pattern));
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
        down_into_drawing(window);
        let shown = window.shown_pattern().expect("the pattern's page");
        if shown.page(&window.session.document).note_place().note_under_cursor.is_some() {
            window.perform(key(ERASE_KEY));
        }
        window.perform(key(PUT_NOTE_KEY));
        let is_heard = window.is_playing();
        window.perform(choose(Command::Stop));
        is_heard
    }

    /// The first slot of a track's instrument's keyswitch map named.
    fn name_keyswitch(&mut self, track: TrackId) {
        let document = &mut self.window.session.document;
        let key = InstrumentOwner { song: document.current_song_name(), track }.key();
        let mut slots = vec![NamedKeyswitch::default(); KEYSWITCH_SLOT_COUNT as usize];
        slots[0] = NamedKeyswitch::new(KEYSWITCH_NAME, KEYSWITCH_NOTE).expect("a keyswitch");
        document.change_set(|setlist| {
            let made = setlist.change_instrument(&key, |changed| changed.set_keyswitch_map(slots));
            made.expect("the track's instrument has a keyswitch map");
        });
    }

    /// Whether the box Keyswitch under the notes offers the keyswitch named.
    fn is_keyswitch_offered(&mut self) -> bool {
        self.click_page();
        let window = &mut self.window;
        down_into_drawing(window);
        let button = Focus::BoxButton(RowSection::Keyswitch);
        window.session.navigation.trail_mut().top_mut().cursor = Some(button);
        window.perform(key(Key::Enter));
        let grid = window.live_page().and_then(|page| page.grid).expect("the Roll's drawing");
        grid.drawing.lines.iter().any(|line| line.contains(KEYSWITCH_NAME))
    }

    /// Whether H on the kit's voice under the cursor is heard.
    fn is_voice_heard(&mut self) -> bool {
        self.click_page();
        let window = &mut self.window;
        down_into_drawing(window);
        window.perform(key(HEAR_VOICE_KEY));
        let is_heard = window.is_playing();
        window.perform(choose(Command::Stop));
        is_heard
    }
}

#[test]
fn listen_on_a_pattern_opened_from_a_tracks_clip_plays_through_that_tracks_instrument_though_others_play_it(
) {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.open_from_clip(copy);
    assert!(played.is_listen_heard(), "Listen plays through the clip's track");
    played.open_from_patterns();
    assert!(
        !played.is_listen_heard(),
        "from the window, the first track that plays it, which cannot"
    );
}

/// With the global Audition notes off, a note put on the roll is put silently.
#[test]
fn a_note_put_on_the_roll_with_audition_notes_off_is_put_silently() {
    let mut played = played_by_one_track(TrackType::Normal);
    played.sound_only_through(played.track);
    played.open_from_patterns();
    let session = &mut played.window.session;
    let turned = session.edit(|scope, _| Ok(scope.global.set(&AUDITION_NOTES, Some(false))?));
    turned.expect("Audition notes turned off");
    assert!(!played.is_put_note_heard(), "the note is put silently");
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
fn h_on_a_voice_of_a_kit_pattern_opened_from_a_tracks_clip_is_heard_through_that_tracks_instrument()
{
    let mut played = played_by_one_track(TrackType::Kit);
    let copy = played.copy_track();
    played.sound_only_through(copy);
    played.open_from_clip(copy);
    assert!(played.is_voice_heard(), "the voice is heard through the clip's track");
}

/// The box Keyswitch under the notes of a pattern opened from a track's clip offers the keyswitches of that track's
/// instrument, though another track plays the pattern too; from the window of the patterns, no one instrument is known.
#[test]
fn the_box_keyswitch_of_a_pattern_opened_from_a_tracks_clip_offers_that_tracks_keyswitches() {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.name_keyswitch(copy);
    played.open_from_clip(copy);
    assert!(played.is_keyswitch_offered(), "the clip's track's instrument");
    played.open_from_patterns();
    assert!(!played.is_keyswitch_offered(), "from the window, two tracks play it");
}
