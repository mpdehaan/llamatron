// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ctrl+N makes a new one of what the cursor is on: on a `+` of Arrange what ENTER does there; in the window of the songs
//! a song; in the sidebar's list an item of the mode shown, where a plain A adds nothing.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::messages::MSG_NEW_SONG_PROMPT;

use super::choose;
use crate::testing::constants::{ADD_KEY, NEW_SONG, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// A letter that adds nothing in the lists.
const ADD_LETTER: Key = Key::Character('a');

/// On the `+` under the scenes and the melodic tracks' `+`, Ctrl+N adds as ENTER does.
#[test]
fn ctrl_n_on_a_plus_adds_as_enter_does() {
    let track_plus = Focus::AddTrack { is_drums: false, scene: None };
    for plus in [track_plus, Focus::AddScene] {
        for key in [Key::Enter, ADD_KEY] {
            let mut reader = UiDescriptionReader::new();
            let before = (reader.track_names().len(), reader.scene_names().len());
            walk_to(&mut reader, &plus);
            reader.press(key);
            let after = (reader.track_names().len(), reader.scene_names().len());
            let expected = if plus == Focus::AddScene {
                (before.0, before.1 + 1)
            } else {
                (before.0 + 1, before.1)
            };
            assert_eq!(after, expected, "{key:?} on {plus:?}");
        }
    }
}

/// The cursor put on a `+` of Arrange by the arrows: Right along the tracks' names, or Down along the scenes'.
fn walk_to(reader: &mut UiDescriptionReader, plus: &Focus) {
    let (start, way) = match plus {
        Focus::AddScene => (TEST_SCENE, Key::Down),
        _ => (TEST_TRACK, Key::Right),
    };
    assert!(reader.click(start, UiClickCount::Single));
    for _ in 0..=reader.track_names().len() + reader.scene_names().len() {
        if reader.cursor().as_ref() == Some(plus) {
            return;
        }
        reader.press(way);
    }
    panic!("{way:?} never reaches {plus:?}");
}

/// The box for a new song's name, opened by Ctrl+N in the window of the songs.
pub(super) fn ask_new_song(reader: &mut UiDescriptionReader) {
    reader.send(choose(Command::Songs));
    reader.press(ADD_KEY);
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_SONG_PROMPT));
}

/// A song of this name added from the window of the songs.
pub(super) fn add_song(reader: &mut UiDescriptionReader, name: &str) {
    ask_new_song(reader);
    assert!(reader.type_in_box(name));
    reader.press(Key::Enter);
}

/// In the window of the songs Ctrl+N asks a new song's name, as its button does, and OK turns to the song.
#[test]
fn ctrl_n_in_the_window_of_the_songs_adds_a_song() {
    let mut reader = UiDescriptionReader::new();
    add_song(&mut reader, NEW_SONG);
    assert_eq!(reader.song_name(), NEW_SONG);
}

/// In the sidebar's Scales a plain A adds nothing, and Ctrl+N adds a scale, the cursor on it.
#[test]
fn ctrl_n_adds_to_the_sidebars_list_and_a_plain_a_does_not() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::SCALES));
    let before = reader.sidebar_rows();
    let first = before.first().cloned().expect("the set has a scale");
    assert!(reader.click(&first, UiClickCount::Single));
    reader.press(ADD_LETTER);
    assert_eq!(reader.sidebar_rows(), before, "A adds nothing");
    reader.press(ADD_KEY);
    assert_eq!(reader.sidebar_rows().len(), before.len() + 1, "Ctrl+N adds a scale");
}
