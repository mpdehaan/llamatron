// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ctrl+N makes a new one of what the cursor is on (4010, 4016): on Arrange a track after the track, a scene after the
//! scene, and on an empty cell or a `+` what ENTER does there; in the songs' dropdown a song; in the sidebar's list an
//! item of the mode shown. I still inserts on Arrange, and the letters A, P and B add nothing.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::messages::MSG_NEW_SONG_PROMPT;
use llamatron_strings::text::window::ActionTitle;

use super::choose;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{ADD_KEY, NEW_SONG, TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The key that inserts a track or a scene on Arrange.
const INSERT_KEY: Key = Key::Character('i');
/// The letters that add nothing, on Arrange and in the lists.
const ADD_LETTER: Key = Key::Character('a');
const PLAIN_LETTERS: [Key; 3] = [ADD_LETTER, Key::Character('p'), Key::Character('b')];

/// The set's track and scenes with one scene more, whose cells are empty, by the scene's name.
fn with_empty_scene() -> (UiDescriptionReader, String) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_place(&Focus::AddScene, UiClickCount::Single), "Arrange adds a scene");
    let scenes = reader.scene_names();
    (reader, scenes.last().cloned().expect("a scene was added"))
}

/// The names with the one new to them among those shown after: where it stands, counted from 0, the others as before.
fn place_of_added(before: &[String], after: &[String]) -> usize {
    let at = after.iter().position(|name| !before.contains(name)).expect("one was added");
    let others: Vec<String> = after.iter().filter(|name| **name != after[at]).cloned().collect();
    assert_eq!(others, before, "the others stay in their order");
    at
}

/// The rows of the dialog a key opens on an empty cell, the dialog then closed.
fn asked_by(reader: &mut UiDescriptionReader, key: Key) -> Vec<String> {
    reader.press(key);
    let rows = reader.subwindow_rows();
    assert!(!rows.is_empty(), "{key:?} asks the clip's pattern");
    reader.press(Key::Escape);
    rows
}

/// On a track's name Ctrl+N adds a track right after it, as I does, the cursor on the new one, one undo step.
#[test]
fn ctrl_n_on_a_tracks_name_adds_a_track_after_it_as_i_does() {
    let mut reader = UiDescriptionReader::new();
    let before = reader.track_names();
    let at = before.iter().position(|name| name == TEST_TRACK).expect("the track is shown");
    for key in [ADD_KEY, INSERT_KEY] {
        assert!(reader.click(TEST_TRACK, UiClickCount::Single));
        reader.press(key);
        let after = reader.track_names();
        assert_eq!(place_of_added(&before, &after), at + 1, "{key:?}");
        assert_eq!(reader.cursor(), reader.track_header(&after[at + 1]), "{key:?}");
        reader.press(UNDO_KEY);
        assert_eq!(reader.track_names(), before, "{key:?} is one undo step");
    }
}

/// On a scene's name, and on a clip of the scene, Ctrl+N adds a scene right after it, as I does.
#[test]
fn ctrl_n_on_a_scenes_name_or_a_clip_adds_a_scene_after_it_as_i_does() {
    let mut reader = UiDescriptionReader::new();
    let before = reader.scene_names();
    let at = before.iter().position(|name| name == TEST_SCENE).expect("the scene is shown");
    let scene = reader.scene_header(TEST_SCENE).expect("the scene's name");
    let clip = reader.cell(TEST_TRACK, TEST_SCENE).expect("the scene's clip");
    for place in [scene, clip] {
        for key in [ADD_KEY, INSERT_KEY] {
            assert!(reader.click_place(&place, UiClickCount::Single));
            reader.press(key);
            let scenes = reader.scene_names();
            assert_eq!(scenes.len(), before.len() + 1, "{key:?} on {place:?} adds a scene");
            let added = reader.scene_header(&scenes[at + 1]);
            assert_eq!(reader.cursor(), added, "{key:?} on {place:?}: the cursor on the new one");
            reader.press(UNDO_KEY);
            assert_eq!(reader.scene_names(), before, "{key:?} is one undo step");
        }
    }
}

/// On an empty cell Ctrl+N asks the clip's pattern as ENTER does, and I still inserts a scene.
#[test]
fn ctrl_n_on_an_empty_cell_asks_as_enter_does_and_i_inserts_a_scene() {
    let (mut reader, empty) = with_empty_scene();
    assert!(reader.click_cell(TEST_TRACK, &empty, UiClickCount::Single));
    let by_enter = asked_by(&mut reader, Key::Enter);
    assert_eq!(asked_by(&mut reader, ADD_KEY), by_enter);
    let before = reader.scene_names();
    reader.press(INSERT_KEY);
    assert_eq!(reader.scene_names().len(), before.len() + 1, "I inserts a scene");
}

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

/// A, P and B on an empty cell, on a scene's name and on a track's name add nothing and ask nothing.
#[test]
fn a_p_and_b_add_nothing_on_arrange() {
    let (mut reader, empty) = with_empty_scene();
    let cell = reader.cell(TEST_TRACK, &empty).expect("the empty cell");
    let places = [Some(cell), reader.scene_header(TEST_SCENE), reader.track_header(TEST_TRACK)];
    let before = reader.window().session.document.setlist().clone();
    for place in places.into_iter().flatten() {
        assert!(reader.click_place(&place, UiClickCount::Single));
        for key in PLAIN_LETTERS {
            reader.press(key);
            assert!(!reader.is_subwindow_open(), "{key:?} on {place:?} asks nothing");
            assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))), "{key:?}");
        }
    }
    assert_eq!(*reader.window().session.document.setlist(), before, "nothing is added");
}

/// In the songs' dropdown Ctrl+N asks a new song's name, as its last row does, and OK turns to the song.
#[test]
fn ctrl_n_in_the_songs_dropdown_adds_a_song() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::Songs));
    reader.press(ADD_KEY);
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_SONG_PROMPT));
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(Key::Enter);
    let song = reader.top_bar().map(|bar| bar.song.name.clone());
    assert_eq!(song.as_deref(), Some(NEW_SONG));
}

/// The legend names Ctrl+N's Add where the cursor is on what it adds to, on Arrange and on a clip's page, and the songs'
/// dropdown open over the page, where Ctrl+N adds a song, leaves it as it was.
#[test]
fn the_legend_names_add_where_ctrl_n_adds_and_a_dropdown_leaves_it_as_it_was() {
    for clicks in [UiClickCount::Single, UiClickCount::Double] {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, clicks));
        let legend = |reader: &UiDescriptionReader| format!("{:?}", reader.legend_entries());
        let shown = legend(&reader);
        let key = ADD_KEY.shown().expect("Ctrl+N shows");
        assert!(reader.legend_entries().contains(&(key.as_str(), ActionTitle::ADD)), "{shown}");
        reader.send(choose(Command::Songs));
        assert_eq!(legend(&reader), shown, "the dropdown leaves the legend");
    }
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
