// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A click on an entry of a page's legend gives its command as its keys do, the cursor left where it is (2474): one
//! that acts on the cursor's step, Insert step, and one on the whole pattern, Size.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern, set};
use crate::testing::constants::SIZED_STEPS;
use crate::testing::UiDescriptionReader;

/// The keys this file presses, each by what it does here.
const INSERT_STEP_KEY: Key = Key::Character('i');
const SIZE_KEY: Key = Key::Character('s');
/// Along the steps to the next step.
const TO_A_STEP: [Key; 1] = [Key::Right];

/// A reader of the window on a melodic pattern's Grid tab, the cursor on one of its steps, and the pattern's name.
fn on_a_step() -> (UiDescriptionReader, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::GRID);
    let mut reader = UiDescriptionReader::of(window);
    for key in TO_A_STEP {
        reader.press(key);
    }
    (reader, name)
}

/// The pattern's count of steps as the window's set holds it.
fn step_count(reader: &UiDescriptionReader, name: &str) -> Option<i128> {
    reader.window().session.document.setlist().pattern(name).map(|pattern| pattern.step_count())
}

#[test]
fn a_click_on_insert_step_in_the_legend_puts_a_step_in_where_the_key_does_leaving_the_cursor() {
    let (mut pressed, name) = on_a_step();
    let (mut clicked, _) = on_a_step();
    let (cursor, steps) = (clicked.cursor(), step_count(&clicked, &name));
    pressed.press(INSERT_STEP_KEY);
    assert!(clicked.click_legend(ActionTitle::INSERT_STEP), "the legend offers Insert step");
    assert_eq!(step_count(&clicked, &name), steps.map(|steps| steps + 1));
    assert_eq!(set(clicked.window()), set(pressed.window()));
    assert_eq!(clicked.cursor(), cursor, "a click on the legend leaves the cursor");
}

#[test]
fn a_click_on_size_in_the_legend_sizes_the_pattern_as_the_key_does_leaving_the_cursor() {
    let (mut pressed, name) = on_a_step();
    let (mut clicked, _) = on_a_step();
    let typed = SIZED_STEPS.to_string();
    pressed.press(SIZE_KEY);
    assert!(clicked.click_legend(ActionTitle::SIZE), "the legend offers Size");
    assert_eq!(clicked.subwindow(), pressed.subwindow(), "the same question");
    assert_eq!(clicked.cursor(), pressed.cursor(), "a click on the legend leaves the cursor");
    for reader in [&mut pressed, &mut clicked] {
        assert!(reader.type_in_box(&typed));
        reader.press(Key::Enter);
        // Steps that hold notes are cut only after YES.
        reader.press(Key::Enter);
    }
    assert_eq!(step_count(&clicked, &name), Some(i128::from(SIZED_STEPS)));
    assert_eq!(set(clicked.window()), set(pressed.window()));
}
