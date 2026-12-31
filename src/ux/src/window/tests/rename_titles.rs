// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The box that Name opens on a clip's page and on a scene's is titled with the name that the clip or the scene is shown
//! by: its own, or, where it has none, its pattern's or its place's.

use llamatron_document::testing::test_names::HOOK;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{MSG_NAME_LABEL, MSG_SETTINGS_TAB};

use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::scene_names::{window_with_unnamed_scenes, PLAYED_ONCE_NAME};

/// The key that names what a page shows.
const RENAME_KEY: Key = Key::Character('n');

/// ENTER on the Name of the settings shown opens its box; the box's title.
fn open_name_box(reader: &mut UiDescriptionReader) -> Option<String> {
    reader.click(MSG_NAME_LABEL, UiClickCount::Single);
    reader.press(Key::Enter);
    reader.subwindow_title().map(str::to_string)
}

#[test]
fn the_box_that_renames_a_clip_is_titled_with_the_name_it_is_shown_by() {
    let mut reader = UiDescriptionReader::new();
    reader.open_clip_settings(TEST_TRACK, TEST_SCENE);
    assert_eq!(open_name_box(&mut reader).as_deref(), Some("Rename clip (stabs)"));
    reader.type_in_box(HOOK);
    reader.press(Key::Enter);
    assert_eq!(open_name_box(&mut reader).as_deref(), Some("Rename clip (hook)"));
}

#[test]
fn the_box_that_renames_a_scene_is_titled_with_the_name_it_is_shown_by() {
    let unnamed = UiDescriptionReader::of(window_with_unnamed_scenes());
    let cases = [
        (UiDescriptionReader::new(), TEST_SCENE, "Rename scene (intro)"),
        (unnamed, PLAYED_ONCE_NAME, "Rename scene (scene-3)"),
    ];
    for (mut reader, scene, title) in cases {
        reader.click_place(&reader.scene_header(scene), UiClickCount::Double);
        reader.press(RENAME_KEY);
        assert_eq!(reader.subwindow_title(), Some(title), "by the key on the scene's page");
        reader.press(Key::Escape);
        reader.click(MSG_SETTINGS_TAB, UiClickCount::Single);
        assert_eq!(open_name_box(&mut reader).as_deref(), Some(title), "on Name");
    }
}
