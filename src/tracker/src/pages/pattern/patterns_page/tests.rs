// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `patterns_page`.

use llamatron_names::page_names;

use super::*;
use crate::keybindings::Shared as SharedKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

/// The Patterns page open on the set of grouped patterns.
fn grouped_patterns_page() -> Tracker {
    Scenario::GROUPED_PATTERNS.on_patterns()
}

/// Up from a tab's first pattern goes to the row of tabs, Right there chooses the next group, and Down goes into it,
/// onto its first pattern by name.
#[test]
fn up_from_the_first_pattern_reaches_the_tabs_and_down_enters_the_next_group() {
    let bass = "bass";
    let leads = "leads";
    let low = "low";
    let hook = "hook";
    let mut tracker = grouped_patterns_page();
    let screen = Screen::of(&tracker);
    assert_eq!(screen.chosen_tab().as_deref(), Some(bass));
    assert!(screen.cursor_row().is_some_and(|row| row.contains(low)));
    tracker.press(llamatron_names::keys::UP);
    assert_eq!(tracker.screen_drawn().map.place(), page_names::TABS);
    tracker.press(llamatron_names::keys::RIGHT);
    assert_eq!(Screen::of(&tracker).chosen_tab().as_deref(), Some(leads));
    tracker.press(llamatron_names::keys::DOWN);
    let screen = Screen::of(&tracker);
    assert!(screen.cursor_row().is_some_and(|row| row.contains(hook)));
    assert!(
        screen.offers(&SharedKeys::TO_TABS),
        "under the tabs, Tab goes up to them"
    );
}

/// A search looks through every group, and its ENTER leaves the cursor on the pattern found, its group's tab chosen.
#[test]
fn a_search_keeps_the_pattern_found_and_chooses_its_group() {
    let leads = "leads";
    let tune = "tune";
    let mut tracker = grouped_patterns_page();
    tracker.press(first_key(&Keys::SEARCH));
    for character in tune.chars() {
        tracker.press(&character.to_string());
    }
    tracker.press(first_key(&Keys::SEARCH_KEEP));
    let screen = Screen::of(&tracker);
    assert_eq!(screen.chosen_tab().as_deref(), Some(leads));
    assert!(screen.cursor_row().is_some_and(|row| row.contains(tune)));
}
