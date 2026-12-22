// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange of a song of many scenes: a click on any of its scenes' names and cells puts the cursor there.

use llamatron_document::testing::fixtures;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;

use crate::testing::constants::{COPY_KEY, WIZARD_SEED};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// The key that pastes what was copied on Arrange.
const PASTE_KEY: Key = Key::Character('v');
/// More scenes than any song that comes with the program has.
const MANY_SCENES: usize = 45;

/// Every scene's name and every cell of the scenes past a number of them.
fn places_after(reader: &UiDescriptionReader, scenes: usize) -> Vec<Focus> {
    let song = reader.window().session.document.song();
    let tracks = song.track_ids();
    let places = song.scenes().iter().skip(scenes).flat_map(|scene| {
        let cells = tracks.iter().map(|track| Focus::Clip { track: *track, scene: scene.id() });
        std::iter::once(Focus::SceneHeader(scene.id())).chain(cells)
    });
    places.collect()
}

#[test]
fn a_click_on_any_scene_or_cell_of_a_song_of_many_scenes_puts_the_cursor_there() {
    let song = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(song)));
    let shipped = reader.scene_names().len();
    let first = places_after(&reader, 0).remove(0);
    assert!(reader.click_place(&first, UiClickCount::Single), "the first scene's name is clicked");
    for _ in shipped..MANY_SCENES {
        reader.press(COPY_KEY);
        reader.press(PASTE_KEY);
        reader.press(Key::Enter);
    }
    assert_eq!(reader.scene_names().len(), MANY_SCENES);
    for place in places_after(&reader, shipped) {
        assert!(reader.click_place(&place, UiClickCount::Single), "{place:?} is on the page");
        assert_eq!(reader.cursor(), Some(place));
    }
}
