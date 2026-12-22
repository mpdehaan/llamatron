// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which track's instrument a pattern is heard through, as a person hears it: by Listen, by a note put on its roll and
//! by H on a kit's voice; a pattern only one track plays, opened from the sidebar, through that track's, and a pattern
//! opened through a track's clip through that track's, though other tracks play it too; and, through the same track,
//! which instrument's Instrument page I opens from a kit's grid and whose keyswitch slots K offers on a note.
//!
//! Each scenario leaves one track that can sound, a built-in synth's, and makes every other track's instrument an
//! external MIDI device's that this computer does not list, which refuses to play: what is heard was heard through the
//! one track left.

use llamatron_core::editing::value_error::ValueError;
use llamatron_document::testing::test_names::{NOWHERE, OTHER};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::global::midi_input::AUDITION_NOTES;
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::{Instrument, DEVICE, SOUND_ENGINE};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::uses::tracks_naming_in;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sound_tabs::kit_voice_item;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_strings::messages::MSG_KEYSWITCH_SEVERAL_INSTRUMENTS;

use super::*;
use crate::testing::click_sidebar_row;
use crate::window::pattern_edits_tests::down_into_drawing;

/// The keys these tests press, each by what it does here.
const PUT_NOTE_KEY: Key = Key::Space;
const ERASE_KEY: Key = Key::Backspace;
const HEAR_VOICE_KEY: Key = Key::Character('h');
const JUMP_KEY: Key = Key::Character('j');
const OPEN_INSTRUMENT_KEY: Key = Key::Character('i');
const KEYSWITCH_KEY: Key = Key::Character('k');

/// A pattern of a kind that only one track of the tests' set plays, that track, and a scene where it plays it.
struct UiPlayedPattern {
    window: UiWindow,
    pattern: String,
    track: TrackId,
    scene: SceneId,
}

/// The tests' set, a pattern of a kind that only one track plays; what plays runs on a test's clock that stands still,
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
                let made =
                    setlist.change_instrument(key, |held| play_through_device(held, NOWHERE));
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
        top.cursor = Some(Focus::Row(ListRowId::new(&self.pattern)));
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
        down_into_drawing(window, tabs::ROLL);
        let shown = window.shown_pattern().expect("the pattern's page");
        if shown.page(&window.session.document).note_place().note_under_cursor.is_some() {
            window.perform(key(ERASE_KEY));
        }
        window.perform(key(PUT_NOTE_KEY));
        let is_heard = window.is_playing();
        window.perform(choose(Command::Stop));
        is_heard
    }

    /// The track whose Instrument page I on the Kit opens; none where nothing opens.
    fn kit_instrument_opened(&mut self) -> Option<TrackId> {
        self.click_page();
        let window = &mut self.window;
        down_into_drawing(window, tabs::KIT);
        window.perform(key(OPEN_INSTRUMENT_KEY));
        match window.page_address() {
            PageAddress::Track { track, .. } => Some(*track),
            _ => None,
        }
    }

    /// The line naming the instrument whose slots K's Keyswitch dialog offers on a note of the Roll.
    fn keyswitch_instrument_line(&mut self) -> Option<String> {
        self.click_page();
        let window = &mut self.window;
        down_into_drawing(window, tabs::ROLL);
        let shown = window.shown_pattern()?;
        if shown.page(&window.session.document).note_place().note_under_cursor.is_none() {
            window.perform(key(PUT_NOTE_KEY));
        }
        window.perform(key(KEYSWITCH_KEY));
        match window.session.dialog()? {
            OpenDialog::Keyswitch(picker) => Some(picker.instrument_text().to_string()),
            _ => None,
        }
    }

    /// The label of a track's instrument, as the Keyswitch dialog names it.
    fn instrument_label_of(&self, track: TrackId) -> String {
        let document = &self.window.session.document;
        let key = InstrumentOwner { song: document.current_song_name(), track }.key();
        instrument_label(document.setlist(), &key)
    }

    /// Whether H on the kit's voice under the cursor is heard.
    fn is_voice_heard(&mut self) -> bool {
        self.click_page();
        let window = &mut self.window;
        down_into_drawing(window, tabs::KIT);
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

/// With the global Audition notes off, a note put on the roll is put silently (MIDI-1.15).
#[test]
fn a_note_put_on_the_roll_with_audition_notes_off_is_put_silently() {
    let mut played = played_by_one_track(TrackType::Normal);
    played.sound_only_through(played.track);
    played.open_from_sidebar();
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

/// I on a kit pattern's Kit opens the Instrument page of the track whose clip opened its page, though another track
/// plays it too, as the text UI's did (G-107b); from the sidebar, the first track that plays it.
#[test]
fn i_on_a_kit_pattern_opened_from_a_tracks_clip_opens_that_tracks_instrument() {
    let mut played = played_by_one_track(TrackType::Kit);
    let copy = played.copy_track();
    played.open_from_clip(copy);
    assert_eq!(played.kit_instrument_opened(), Some(copy), "the clip's track");
    played.open_from_sidebar();
    assert_eq!(played.kit_instrument_opened(), Some(played.track), "the first that plays it");
}

/// I on a kit pattern's Kit opens its track's Instrument page on the Oscillators tab, the voice under the kit's cursor
/// chosen there, as the text UI opened it (G-110e).
#[test]
fn i_on_a_kit_pattern_opens_the_oscillators_tab_on_the_voice_under_the_cursor() {
    let mut played = played_by_one_track(TrackType::Kit);
    played.open_from_sidebar();
    played.click_page();
    let window = &mut played.window;
    down_into_drawing(window, tabs::KIT);
    window.perform(key(Key::Up));
    let shown = window.shown_pattern().expect("the pattern's page");
    let voice = shown.page(&window.session.document).kit_voice_number();
    window.perform(key(OPEN_INSTRUMENT_KEY));
    let instrument = PageAddress::Track { track: played.track, half: TrackHalf::Instrument };
    assert_eq!(*window.page_address(), instrument, "its track's Instrument page");
    let visit = window.session.navigation.trail().top();
    assert_eq!(visit.tab, Some(part_tabs::OSCILLATORS), "the Oscillators tab");
    assert_eq!(
        visit.chosen_items(),
        [kit_voice_item(voice)],
        "the voice under the cursor is chosen"
    );
}

/// I on the Kit of a kit instrument's preview pattern, which its Instrument page's Preview pattern opened, opens
/// nothing, as the text UI refused it (G-110d).
#[test]
fn i_on_a_kit_instruments_preview_pattern_opens_nothing() {
    let mut played = played_by_one_track(TrackType::Kit);
    let window = &mut played.window;
    let instrument = PageAddress::Track { track: played.track, half: TrackHalf::Instrument };
    assert!(window.open(instrument), "the track's Instrument page opens");
    window.perform(choose(Command::PreviewPattern));
    let preview = window.page_address().clone();
    let is_pattern = matches!(preview, PageAddress::Item { mode: SidebarMode::Patterns, .. });
    assert!(is_pattern, "the preview pattern opens");
    played.click_page();
    let window = &mut played.window;
    down_into_drawing(window, tabs::KIT);
    window.perform(key(OPEN_INSTRUMENT_KEY));
    assert_eq!(*window.page_address(), preview, "the preview pattern's page stays");
}

/// K on a note of a pattern opened from a track's clip offers the keyswitch slots of that track's instrument, though
/// another track plays it too, as the text UI's did (G-107a); from the sidebar, no one instrument is known.
#[test]
fn k_on_a_pattern_opened_from_a_tracks_clip_offers_that_tracks_keyswitches() {
    let mut played = played_by_one_track(TrackType::Normal);
    let copy = played.copy_track();
    played.open_from_clip(copy);
    let line = played.keyswitch_instrument_line();
    assert_eq!(line, Some(played.instrument_label_of(copy)), "the clip's track's instrument");
    played.window.perform(key(Key::Escape));
    played.open_from_sidebar();
    let line = played.keyswitch_instrument_line();
    let several = MSG_KEYSWITCH_SEVERAL_INSTRUMENTS.to_string();
    assert_eq!(line, Some(several), "from the sidebar, two tracks play it");
}
