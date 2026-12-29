// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home, as a person presses it: on Arrange the cursor goes to the corner, and in a pattern's piano roll to its first
//! step.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern};
use crate::window::UiWindow;

/// A clip of the tests' set, by its track and scene.
const CLIP_TRACK: &str = TEST_TRACK;
const CLIP_SCENE: &str = TEST_SCENE;
/// The presses along a drawing's steps.
const ALONG_STEPS: [Key; 2] = [Key::Right, Key::Right];
/// A pattern's first step.
const FIRST_STEP: usize = 0;

/// On Arrange, Home from a clip puts the cursor on the corner, and the legend does not show Home.
#[test]
fn home_on_arrange_puts_the_cursor_on_the_corner() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(CLIP_TRACK, CLIP_SCENE, UiClickCount::Single), "a clip of the set");
    assert_eq!(reader.cursor(), reader.cell(CLIP_TRACK, CLIP_SCENE), "the cursor on the clip");
    reader.press(Key::Home);
    assert_eq!(reader.cursor(), Some(Focus::Corner));
    assert!(!reader.click_legend(ActionTitle::HOME), "the legend leaves Home to the keys list");
}

/// Where a pattern's step is under the cursor.
fn cursor_step(window: &UiWindow) -> Option<usize> {
    let shown = window.shown_pattern()?;
    Some(shown.page(&window.session.document).note_place().step)
}

/// In a pattern's piano roll, Home from a later step puts the cursor on the first step, still in the roll.
#[test]
fn home_in_the_piano_roll_puts_the_cursor_on_the_first_step() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    let mut reader = UiDescriptionReader::of(window);
    for key in ALONG_STEPS {
        reader.press(key);
    }
    assert_ne!(cursor_step(reader.window()), Some(FIRST_STEP), "the cursor is further on");
    reader.press(Key::Home);
    assert_eq!(cursor_step(reader.window()), Some(FIRST_STEP));
    assert_eq!(reader.cursor(), Some(Focus::GridCell), "the cursor stays in the roll");
}
