// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The top bar's Play on every kind of page: a click on it starts the song, from its first scene everywhere but on a
//! scene and a clip, and leaves the page shown; with Listen, which stands under the page alone, each of the two lit for
//! what it started, a click on the other taking its place; and its key, Space, starting nothing but on Arrange and a
//! scene's page, as its hint says.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ACTION_HINT};
use llamatron_strings::{fill, named};

use super::*;
use crate::testing::constants::TEST_SET;
use crate::testing::live_pages::{live_addresses, on_first_mixer};
use crate::testing::UiDescriptionReader;
use crate::window::tests::song_wizard::{raise_tempo, SONG_WIZARD_KEY};

/// The key that listens to what the page shows.
const LISTEN_KEY: Key = Key::Character('l');
/// The scene the song starts from.
const FIRST_SCENE: usize = 0;

/// Click a button of the top bar, which must stand there and act.
fn click_top_bar(reader: &mut UiDescriptionReader, command: Command) {
    let state = button_state(reader, KeyRegion::TopBar, command);
    assert!(state.is_some_and(Availability::can_act), "{command:?} can be clicked: {state:?}");
    reader.send(choose(command));
}

/// Click Listen under the page, which must stand there.
fn click_listen(reader: &mut UiDescriptionReader) {
    let state = button_state(reader, KeyRegion::PageButtons, Command::Listen);
    assert!(state.is_some_and(Availability::can_act), "Listen can be clicked: {state:?}");
    reader.click_button(KeyRegion::PageButtons, Command::Listen);
}

/// The state a region's button shows; none where it does not stand there.
fn button_state(
    reader: &UiDescriptionReader,
    region: KeyRegion,
    command: Command,
) -> Option<Availability> {
    reader.button(region, command).map(|button| button.availability)
}

/// The states of the top bar's Play and of the page's Listen.
fn play_and_listen(reader: &UiDescriptionReader) -> (Option<Availability>, Option<Availability>) {
    let play = button_state(reader, KeyRegion::TopBar, Command::Play);
    (play, button_state(reader, KeyRegion::PageButtons, Command::Listen))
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
    let state = button_state(&reader, KeyRegion::TopBar, Command::Play);
    assert_eq!(state, Some(Availability::Active));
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

/// The page's Listen, then the top bar's Play in its place, then Listen in Play's, then the top bar's Stop, each lit
/// only while what it started plays.
#[test]
fn play_at_the_top_and_listen_under_the_page_are_each_lit_for_their_own_and_stop_stops_either() {
    let (off, on) = (Some(Availability::Enabled), Some(Availability::Active));
    for address in listened_pages() {
        let mut reader = on_page(&address);
        assert_eq!(play_and_listen(&reader), (off, off), "{address:?}");
        click_listen(&mut reader);
        assert_eq!(play_and_listen(&reader), (off, on), "{address:?}: Listen");
        click_top_bar(&mut reader, Command::Play);
        assert_eq!(play_and_listen(&reader), (on, off), "{address:?}: Play in its place");
        let playing = playing_scenes(&reader);
        assert_eq!(playing, BTreeSet::from([FIRST_SCENE]), "{address:?}: at once, the song alone");
        click_listen(&mut reader);
        assert_eq!(play_and_listen(&reader), (off, on), "{address:?}: Listen in its place");
        click_listen(&mut reader);
        assert!(!reader.window().is_playing(), "{address:?}: a click on Listen lit stops it");
        click_top_bar(&mut reader, Command::Play);
        click_top_bar(&mut reader, Command::Stop);
        assert!(!reader.window().is_playing(), "{address:?}: Stop stops the song");
        click_listen(&mut reader);
        click_top_bar(&mut reader, Command::Stop);
        assert!(!reader.window().is_playing(), "{address:?}: Stop stops Listen");
        assert_eq!(play_and_listen(&reader), (off, off), "{address:?}: Stop");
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

/// Every page of the tests' set offers Play alone in the top bar, which starts the song and leaves the page shown; and
/// Listen stands under every page where L listens, and under no other.
#[test]
fn the_top_bar_plays_the_song_on_every_page_and_listen_stands_under_every_page_l_listens_to() {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let addresses = std::iter::once(PageAddress::Arrange).chain(live_addresses(&document));
    for address in addresses {
        let mut reader = on_page(&address);
        assert_eq!(button_state(&reader, KeyRegion::TopBar, Command::Listen), None);
        let has_listen = reader.button(KeyRegion::PageButtons, Command::Listen).is_some();
        let listens = reader.window().dispatcher().command_for(LISTEN_KEY) == Some(Command::Listen);
        assert_eq!(has_listen, listens, "{address:?}: Listen under the page where L listens");
        click_top_bar(&mut reader, Command::Play);
        assert!(!playing_scenes(&reader).is_empty(), "{address:?}: the song plays");
        assert_eq!(*reader.window().page_address(), address, "the page stays shown");
    }
}
