// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The top bar's Play on every kind of page: a click on it plays what the page shows and leaves the page shown, and the
//! clock says what plays; and its key, Space, starts something on Arrange and a scene's page alone, as its hint says.

use std::collections::BTreeSet;

use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_ACTION_HINT, MSG_WINDOW_CLIP_PLAYS, MSG_WINDOW_PREVIEW_PLAYS,
};
use llamatron_strings::{fill, named};

use super::context_bar::test_names::{CLIP, PATTERN, SCALE};
use super::context_bar::{
    on_clip, on_clips_instrument, on_scene, on_sidebars_pattern, on_sidebars_scale, on_track,
};
use super::*;
use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::{UiDescriptionReader, UiReaderOpening};

/// The scene the song starts from.
const FIRST_SCENE: usize = 0;
const LISTEN_KEY: Key = Key::Character('l');

/// Click a button of the top bar, which must stand there and act.
fn click_top_bar(reader: &mut UiDescriptionReader, command: Command) {
    let state = reader.button(KeyRegion::TopBar, command).map(|button| button.availability);
    assert!(state.is_some_and(Availability::can_act), "{command:?} can be clicked: {state:?}");
    reader.send(choose(command));
}

/// The state the top bar's Play shows.
fn play_state(reader: &UiDescriptionReader) -> Option<Availability> {
    reader.button(KeyRegion::TopBar, Command::Play).map(|button| button.availability)
}

/// The scenes of the song playing or waiting to.
fn playing_scenes(reader: &UiDescriptionReader) -> BTreeSet<usize> {
    let transport = reader.window().session.playback.transport();
    let starting = transport.queued_to_start().into_iter().map(|place| place.scene);
    transport.playing_scenes().into_iter().chain(starting).collect()
}

/// The Instrument page of the tests' track, opened from its header.
fn on_tracks_instrument() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    reader
}

fn on_patterns_instrument() -> UiDescriptionReader {
    let mut reader = on_sidebars_pattern();
    reader.click_context(PageName::INSTRUMENT);
    reader
}

#[test]
fn play_on_the_mixers_page_starts_the_song_from_its_first_scene_and_leaves_the_mixer_shown() {
    let mut reader = on_first_mixer();
    let shown = reader.window().page_address().clone();
    click_top_bar(&mut reader, Command::Play);
    assert_eq!(playing_scenes(&reader), BTreeSet::from([FIRST_SCENE]));
    assert_eq!(play_state(&reader), Some(Availability::Active));
    assert_eq!(*reader.window().page_address(), shown, "the Mixer stays shown");
    click_top_bar(&mut reader, Command::Play);
    assert!(!reader.window().is_playing(), "a click on Play lit stops the song");
}

#[test]
fn space_on_the_mixers_page_starts_nothing_and_plays_hint_names_it_only_where_it_works() {
    let hint = |reader: &UiDescriptionReader| {
        reader.button(KeyRegion::TopBar, Command::Play).map(|button| button.hint.clone())
    };
    let mut reader = on_first_mixer();
    reader.press(Key::Space);
    assert!(!reader.window().is_playing(), "Space starts nothing");
    assert_eq!(hint(&reader).as_deref(), Some(ActionTitle::PLAY), "no key that does nothing here");
    let space = Key::Space.shown().expect("Space shows by its name");
    let with_key = named(
        MSG_WINDOW_ACTION_HINT,
        &[(fill::ACTION, ActionTitle::PLAY.into()), (fill::KEY, space.as_str().into())],
    );
    assert_eq!(hint(&UiDescriptionReader::new()), Some(with_key), "on Arrange its key");
}

/// Each page with the words under the clock's time while Play plays there, and the name that the status gives of what
/// Play and L both play.
#[test]
fn play_and_listen_play_what_the_page_shows_and_the_clock_says_what() {
    let song = "";
    let cases: Vec<(&str, UiReaderOpening, &str, Option<&str>)> = vec![
        ("Arrange", UiDescriptionReader::new, song, None),
        ("a clip", on_clip, MSG_WINDOW_CLIP_PLAYS, Some(CLIP)),
        ("a clip's instrument", on_clips_instrument, MSG_WINDOW_CLIP_PLAYS, Some(CLIP)),
        ("a track", on_track, MSG_WINDOW_PREVIEW_PLAYS, Some(TEST_TRACK)),
        ("a track's instrument", on_tracks_instrument, MSG_WINDOW_PREVIEW_PLAYS, Some(TEST_TRACK)),
        ("a pattern", on_sidebars_pattern, MSG_WINDOW_PREVIEW_PLAYS, Some(PATTERN)),
        ("a pattern's instrument", on_patterns_instrument, MSG_WINDOW_PREVIEW_PLAYS, Some(PATTERN)),
        ("a scale", on_sidebars_scale, MSG_WINDOW_PREVIEW_PLAYS, Some(SCALE)),
        ("a scene", on_scene, song, None),
        ("a mixer", on_first_mixer, song, None),
    ];
    for (name, open, what, listened) in cases {
        let mut reader = open();
        let shown = reader.window().page_address().clone();
        let song_length = reader.frame().clock;
        click_top_bar(&mut reader, Command::Play);
        assert_eq!(reader.frame().clock.what_text, what, "{name}");
        assert_eq!(play_state(&reader), Some(Availability::Active), "{name}: Play is lit");
        assert_eq!(*reader.window().page_address(), shown, "{name}: the page stays shown");
        let is_said = |reader: &UiDescriptionReader, listened: &str| {
            reader.status().is_some_and(|status| status.text.contains(listened))
        };
        assert!(listened.is_none_or(|listened| is_said(&reader, listened)), "{name}: Play");
        click_top_bar(&mut reader, Command::Stop);
        assert_eq!(reader.frame().clock, song_length, "{name}: Stop stops it");
        assert_eq!(play_state(&reader), Some(Availability::Enabled), "{name}: Play is dark");
        if let Some(listened) = listened {
            reader.press(LISTEN_KEY);
            assert_eq!(reader.frame().clock.what_text, what, "{name}: L");
            assert!(is_said(&reader, listened), "{name}: L");
        }
    }
}

/// Play on a scene's page plays the song from that scene.
#[test]
fn play_on_a_scenes_page_plays_the_song_from_that_scene() {
    let mut reader = UiDescriptionReader::new();
    let scene = reader.scene_names().len() - 1;
    let name = reader.scene_names().swap_remove(scene);
    reader.click(&name, UiClickCount::Double);
    click_top_bar(&mut reader, Command::Play);
    assert_eq!(playing_scenes(&reader), BTreeSet::from([scene]));
}
