// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a pattern's drawing is scrolled to, which stays as it is while the page is open.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use crate::testing::roll::glass_of;
use crate::window::input::{UiClickCount, UiGlassRoom};
use crate::window::pattern_edits_tests::{melodic_pattern, on_pattern};
use crate::window::roll_keys_tests::cursor_cell;

/// A glass narrow enough that a pattern's steps do not all fit across it.
const NARROW: UiGlassRoom = glass_of(40, 30);
/// How far before the last step the cursor goes, so that the steps on screen are not those that show the cursor alone.
const STEPS_BACK: usize = 2;
/// The key that renames the sidebar's row under the cursor, and the name the pattern is given.
const RENAME_KEY: Key = Key::Character('n');
const RENAMED: &str = "scrolled tune";

#[test]
fn a_patterns_drawing_stays_scrolled_where_it_was_when_the_pattern_is_renamed_from_the_sidebar() {
    let name = melodic_pattern(&wizard_song());
    let mut reader = on_pattern(&name);
    reader.resize_glass(NARROW);
    reader.press(Key::End);
    let (_, last) = cursor_cell(&reader);
    reader.move_to_step(last - STEPS_BACK);
    let scrolled = reader.steps_on_screen();
    assert!(scrolled.as_ref().is_some_and(|steps| steps.start > 0), "scrolled");
    reader.show_mode(PageName::PATTERNS);
    reader.click(&name, UiClickCount::Single);
    reader.press(RENAME_KEY);
    reader.type_in_box(RENAMED);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place().map(|(_, name)| name), Some(RENAMED));
    assert_eq!(reader.steps_on_screen(), scrolled, "as it was");
}
