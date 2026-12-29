// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a pattern's drawing is scrolled to, which stays as it is while the page is open.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiGlassRoom, UiUserInput};
use crate::window::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern};

/// A glass narrow enough that a pattern's steps do not all fit across it.
const NARROW: UiGlassRoom = UiGlassRoom { lines: 40, columns: 30 };
/// The key that renames the sidebar's row under the cursor, and the name the pattern is given.
const RENAME_KEY: Key = Key::Character('n');
const RENAMED: &str = "scrolled tune";

#[test]
fn a_patterns_drawing_stays_scrolled_where_it_was_when_the_pattern_is_renamed_from_the_sidebar() {
    for tab in [tabs::ROLL, tabs::GRID] {
        let name = melodic_pattern(&wizard_song());
        let mut window = on_pattern(&name);
        window.perform(UiUserInput::Room(NARROW));
        down_into_drawing(&mut window, tab);
        let mut reader = UiDescriptionReader::of(window);
        reader.press(Key::End);
        reader.press(Key::Left);
        reader.press(Key::Left);
        let scrolled = reader.steps_on_screen();
        assert!(scrolled.as_ref().is_some_and(|steps| steps.start > 0), "{tab:?}: scrolled");
        assert!(reader.show_mode(PageName::PATTERNS), "{tab:?}: the sidebar has the patterns");
        assert!(reader.click(&name, UiClickCount::Single), "{tab:?}: the sidebar lists it");
        reader.press(RENAME_KEY);
        assert!(reader.type_in_box(RENAMED), "{tab:?}: Rename asks for a name");
        reader.press(Key::Enter);
        assert_eq!(reader.shown_place().map(|(_, name)| name), Some(RENAMED), "{tab:?}");
        assert_eq!(reader.steps_on_screen(), scrolled, "{tab:?}: as it was");
    }
}
