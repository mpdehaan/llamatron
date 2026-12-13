// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Patterns page: its tabs, its search, and its patterns in the file's order, moved and sorted.

use llamatron_screen_reader::reader::{press, Screen};

use super::*;
use crate::constants::pages;
use crate::keybindings::{Page as PageKeys, Shared as SharedKeys};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;

fn grouped_patterns_page() -> Tracker {
    Scenario::GROUPED_PATTERNS.on_patterns()
}

#[test]
fn up_from_the_first_pattern_reaches_the_tabs_and_down_enters_the_next_group() {
    let bass = "bass";
    let leads = "leads";
    let low = "low";
    let tune = "tune";
    let mut tracker = grouped_patterns_page();
    let screen = Screen::of(&tracker);
    assert_eq!(screen.chosen_tab().as_deref(), Some(bass));
    assert!(screen.cursor_row().is_some_and(|row| row.contains(low)));
    tracker.press(crate::keys::constants::keys::UP);
    assert_eq!(tracker.screen_drawn().map.place(), pages::TABS);
    tracker.press(crate::keys::constants::keys::RIGHT);
    assert_eq!(Screen::of(&tracker).chosen_tab().as_deref(), Some(leads));
    tracker.press(crate::keys::constants::keys::DOWN);
    let screen = Screen::of(&tracker);
    assert!(
        screen.cursor_row().is_some_and(|row| row.contains(tune)),
        "the group's first in the file"
    );
    assert!(screen.has_key(&SharedKeys::TO_TABS), "under the tabs, Tab goes up to them");
}

fn pattern_names(tracker: &Tracker) -> Vec<String> {
    let patterns = tracker.app.session.document.setlist().items(SetSectionWords::PATTERNS);
    patterns.iter().map(|(name, _)| name.clone()).collect()
}

#[test]
fn a_pattern_carried_up_passes_only_the_pattern_above_it_in_its_group() {
    let mut tracker = grouped_patterns_page();
    press(&mut tracker, &Keys::COPY);
    let names = pattern_names(&tracker);
    let copy = names.last().cloned().unwrap_or_default();
    assert!(Screen::of(&tracker).has_key(&Keys::MOVE), "a pattern moves");
    press(&mut tracker, &Keys::MOVE);
    tracker.press(crate::keys::constants::keys::UP);
    press(&mut tracker, &Keys::DROP);
    let mut carried = vec![copy.clone()];
    carried.extend(names[..names.len() - 1].iter().cloned());
    assert_eq!(
        pattern_names(&tracker),
        carried,
        "the copy stands first, past the other groups' patterns"
    );
    let low = "low";
    let lines = Screen::of(&tracker).lines().to_vec();
    let place_of = |name: &str| lines.iter().position(|line| line.contains(&format!(" {name} ")));
    assert!(
        matches!((place_of(&copy), place_of(low)), (Some(above), Some(below)) if above < below),
        "the group's tab shows the copy above the pattern it passed"
    );
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(pattern_names(&tracker), names, "one undo puts the copy back");
}

#[test]
fn sort_puts_every_pattern_in_name_order_for_good() {
    let (low, tune, hook, loose) = ("low", "tune", "hook", "loose");
    let mut tracker = grouped_patterns_page();
    assert_eq!(pattern_names(&tracker), [low, tune, hook, loose], "the file's order");
    assert!(Screen::of(&tracker).has_key(&Keys::SORT), "patterns sort");
    press(&mut tracker, &Keys::SORT);
    assert_eq!(pattern_names(&tracker), [hook, loose, low, tune]);
}

#[test]
fn a_search_keeps_the_pattern_found_and_chooses_its_group() {
    let leads = "leads";
    let tune = "tune";
    let mut tracker = grouped_patterns_page();
    press(&mut tracker, &Keys::SEARCH);
    for character in tune.chars() {
        tracker.press(&character.to_string());
    }
    press(&mut tracker, &Keys::SEARCH_KEEP);
    let screen = Screen::of(&tracker);
    assert_eq!(screen.chosen_tab().as_deref(), Some(leads));
    assert!(screen.cursor_row().is_some_and(|row| row.contains(tune)));
}
