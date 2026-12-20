// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home, as a person presses it (3536 B): the cursor goes to the first thing of the region the keys are in, the one
//! closest to its upper left, on Arrange, on a settings page and in the sidebar; in a pattern's drawing to its first
//! step; never in the legend.

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::window::ActionTitle;

use super::choose;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, wizard_song,
};
use crate::window::UiWindow;

/// A clip of the tests' set, by its track and scene.
const CLIP_TRACK: &str = TEST_TRACK;
const CLIP_SCENE: &str = TEST_SCENE;
/// The presses that move a cursor away from where it starts.
const AWAY: [Key; 3] = [Key::Down, Key::Down, Key::Down];
/// The presses along a drawing's steps.
const ALONG_STEPS: [Key; 2] = [Key::Right, Key::Right];
/// A pattern's first step.
const FIRST_STEP: usize = 0;

/// Each key pressed in turn.
fn press_each(reader: &mut UiDescriptionReader, keys: &[Key]) {
    for key in keys {
        reader.press(*key);
    }
}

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

/// On the set's page, Home from a field further down puts the cursor on the page's first field.
#[test]
fn home_on_a_settings_page_puts_the_cursor_on_its_first_field() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SetSettings));
    press_each(&mut reader, &AWAY);
    let first = reader.details().and_then(|details| details.fields().next()?.id().cloned());
    let first = first.map(Focus::Field);
    assert!(first.is_some(), "the page has a field");
    assert_ne!(reader.cursor(), first, "the cursor stands further down");
    reader.press(Key::Home);
    assert_eq!(reader.cursor(), first);
}

/// In the sidebar's list, Home from a row further down puts the sidebar's cursor on its first row.
#[test]
fn home_in_the_sidebar_puts_its_cursor_on_the_first_row() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::PATTERNS), "the sidebar's Patterns mode");
    press_each(&mut reader, &AWAY);
    let rows = reader.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
    let first = rows.into_iter().next().map(|(_, place)| place);
    assert!(first.is_some(), "the list has rows");
    assert_ne!(reader.sidebar_cursor(), first, "the cursor stands further down");
    reader.press(Key::Home);
    assert_eq!(reader.sidebar_cursor(), first);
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
    press_each(&mut reader, &ALONG_STEPS);
    assert_ne!(cursor_step(reader.window()), Some(FIRST_STEP), "the cursor stands further on");
    reader.press(Key::Home);
    assert_eq!(cursor_step(reader.window()), Some(FIRST_STEP));
    assert_eq!(reader.cursor(), Some(Focus::GridCell), "the cursor stays in the roll");
}
