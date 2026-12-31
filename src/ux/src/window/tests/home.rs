// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home, as a person presses it: on Arrange the cursor goes to the corner, and in a pattern's piano roll to its first
//! step.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::pattern_edits_tests::{melodic_pattern, on_pattern};
use crate::window::roll_keys_tests::cursor_cell;

/// A clip of the tests' set, by its track and scene.
const CLIP_TRACK: &str = TEST_TRACK;
const CLIP_SCENE: &str = TEST_SCENE;
/// A pattern's first step, and one after it.
const FIRST_STEP: usize = 1;
const LATER_STEP: usize = 4;

/// On Arrange, Home from a clip puts the cursor on the corner, and the legend does not show Home.
#[test]
fn home_on_arrange_puts_the_cursor_on_the_corner() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(CLIP_TRACK, CLIP_SCENE, UiClickCount::Single);
    assert_eq!(reader.cursor(), Some(reader.cell(CLIP_TRACK, CLIP_SCENE)), "on the clip");
    reader.press(Key::Home);
    assert_eq!(reader.cursor(), Some(reader.corner()));
    assert!(!reader.is_shown(ActionTitle::HOME), "the legend leaves Home to the keys list");
}

/// In a pattern's piano roll, Home from a later step puts the cursor on the first step, still in the roll.
#[test]
fn home_in_the_piano_roll_puts_the_cursor_on_the_first_step() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.move_to_step(LATER_STEP);
    let (row, _) = cursor_cell(&reader);
    reader.press(Key::Home);
    assert_eq!(cursor_cell(&reader), (row, FIRST_STEP));
    assert!(reader.is_cursor_in_drawing(), "the cursor stays in the roll");
}
