// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The top bar's Play on every kind of page: a click on it starts the song, from its first scene everywhere but on a
//! scene and a clip, and leaves the page shown; beside Listen, each of the two lit for what it started, a click on the
//! other taking its place; and its key, Space, starting nothing but on Arrange and a scene's page, as its hint says.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ACTION_HINT};
use llamatron_strings::{fill, named};

use super::*;
use crate::description::button_bar::UiBarButton;
use crate::testing::constants::TEST_SET;
use crate::testing::live_pages::{live_addresses, on_first_mixer};
use crate::testing::UiDescriptionReader;
use crate::window::tests::song_wizard::{raise_tempo, SONG_WIZARD_KEY};

/// The scene the song starts from.
const FIRST_SCENE: usize = 0;

/// Click a button of the top bar, which must stand there and act.
fn click_top_bar(reader: &mut UiDescriptionReader, command: Command) {
    let state = button_state(reader, command);
    assert!(state.is_some_and(Availability::can_act), "{command:?} can be clicked: {state:?}");
    reader.send(choose(command));
}

/// The state a button of the top bar shows; none where it does not stand there.
fn button_state(reader: &UiDescriptionReader, command: Command) -> Option<Availability> {
    top_bar_button(reader, command).map(|button| button.availability)
}

/// A button of the top bar; none where it does not stand there.
fn top_bar_button(reader: &UiDescriptionReader, command: Command) -> Option<&UiBarButton> {
    reader.top_bar()?.buttons.iter().find(|button| button.action == command)
}

/// The states of Play and of Listen.
fn play_and_listen(reader: &UiDescriptionReader) -> (Option<Availability>, Option<Availability>) {
    (button_state(reader, Command::Play), button_state(reader, Command::Listen))
}

/// The scenes of the song playing or waiting to.
fn playing_scenes(reader: &UiDescriptionReader) -> BTreeSet<usize> {
    let transport = reader.window().session.playback.transport();
    let starting = transport.queued_to_start().into_iter().map(|place| place.scene);
    transport.playing_scenes().into_iter().chain(starting).collect()
}

/// The tests' set with a page open.
fn on_page(address: &PageAddress) -> UiDescriptionReader {
    let mut window = test_window();
    window.open(address.clone());
    assert_eq!(window.page_address(), address);
    UiDescriptionReader::of(window)
}

/// The page of a clip and a track's Instrument page, which have something of their own to listen to.
fn listened_pages() -> Vec<PageAddress> {
    let window = test_window();
    let track = track_id(&window, TEST_TRACK);
    let clip = PageAddress::Clip { track, scene: scene_id(&window, TEST_SCENE) };
    vec![clip, PageAddress::Track { track, half: TrackHalf::Instrument }]
}

#[test]
fn play_on_the_mixers_page_starts_the_song_from_its_first_scene_and_leaves_the_mixer_shown() {
    let mut reader = on_first_mixer();
    let shown = reader.window().page_address().clone();
    click_top_bar(&mut reader, Command::Play);
    assert_eq!(playing_scenes(&reader), BTreeSet::from([FIRST_SCENE]));
    assert_eq!(button_state(&reader, Command::Play), Some(Availability::Active));
    assert_eq!(*reader.window().page_address(), shown, "the Mixer stays shown");
    click_top_bar(&mut reader, Command::Play);
    assert!(!reader.window().is_playing(), "a click on Play lit stops the song");
}

#[test]
fn space_on_the_mixers_page_starts_nothing_and_plays_hint_names_it_only_where_it_works() {
    let hint = |reader: &UiDescriptionReader| {
        top_bar_button(reader, Command::Play).map(|button| button.hint.clone())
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

/// Play and Listen stand side by side: Listen, then Play in its place, then Listen in Play's, then Stop, each lit only
/// while what it started plays.
#[test]
fn play_and_listen_side_by_side_are_each_lit_for_their_own_and_each_takes_the_others_place() {
    let (off, on) = (Some(Availability::Enabled), Some(Availability::Active));
    for address in listened_pages() {
        let mut reader = on_page(&address);
        assert_eq!(play_and_listen(&reader), (off, off), "{address:?}");
        click_top_bar(&mut reader, Command::Listen);
        assert_eq!(play_and_listen(&reader), (off, on), "{address:?}: Listen");
        click_top_bar(&mut reader, Command::Play);
        assert_eq!(play_and_listen(&reader), (on, off), "{address:?}: Play in its place");
        let playing = playing_scenes(&reader);
        assert_eq!(playing, BTreeSet::from([FIRST_SCENE]), "{address:?}: at once, the song alone");
        click_top_bar(&mut reader, Command::Listen);
        assert_eq!(play_and_listen(&reader), (off, on), "{address:?}: Listen in its place");
        click_top_bar(&mut reader, Command::Listen);
        assert!(!reader.window().is_playing(), "{address:?}: a click on Listen lit stops it");
        for command in [Command::Play, Command::Listen] {
            click_top_bar(&mut reader, command);
            click_top_bar(&mut reader, Command::Stop);
            assert!(!reader.window().is_playing(), "{address:?}: Stop stops {command:?}");
            assert_eq!(play_and_listen(&reader), (off, off), "{address:?}: Stop");
        }
        reader.press(Key::Space);
        assert_ne!(play_and_listen(&reader).0, on, "{address:?}: Space starts no song");
    }
}

/// Play on the song wizard's page starts the song and leaves the wizard open with its choices, asking nothing.
#[test]
fn play_on_the_song_wizards_page_starts_the_song_and_asks_nothing() {
    let mut reader = UiDescriptionReader::new();
    reader.press(SONG_WIZARD_KEY);
    raise_tempo(&mut reader);
    let wizard = reader.window().page_address().clone();
    click_top_bar(&mut reader, Command::Play);
    assert_eq!(playing_scenes(&reader), BTreeSet::from([FIRST_SCENE]));
    assert!(!reader.is_subwindow_open(), "nothing is asked");
    assert_eq!(*reader.window().page_address(), wizard, "the wizard stays open as it was");
}

/// Every page of the tests' set offers Play, which starts the song and leaves the page shown.
#[test]
fn play_is_offered_and_starts_the_song_on_every_page() {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let addresses = std::iter::once(PageAddress::Arrange).chain(live_addresses(&document));
    for address in addresses {
        let mut reader = on_page(&address);
        click_top_bar(&mut reader, Command::Play);
        assert!(!playing_scenes(&reader).is_empty(), "{address:?}: the song plays");
        assert_eq!(*reader.window().page_address(), address, "the page stays shown");
    }
}
