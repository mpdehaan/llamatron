// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Song page.

use super::*;
use crate::keybindings::FieldPage as FieldKeys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_to, press, Screen};

#[test]
fn enter_on_the_export_button_starts_the_export() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    go_to(&mut tracker, &[labels::PageName::EXPORT]);
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(
        Screen::of(&tracker).dialog_title().as_deref(),
        Some(messages::MSG_SAVE_BEFORE_EXPORT_TITLE)
    );
}

#[test]
fn stepping_the_visualizer_back_to_the_sets_choice_leaves_the_songs_own_out() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    let label = labels::MSG_VISUALIZER_LABEL;
    let sets_choice = labels::MSG_SETS_VISUALIZER_CHOICE;
    let shows_sets_choice = |tracker: &Tracker| {
        let value = Screen::of(tracker).value_at_cursor(label);
        value.is_some_and(|value| value.starts_with(sets_choice))
    };
    go_to(&mut tracker, &[label]);
    assert!(shows_sets_choice(&tracker));
    press(&mut tracker, &FieldKeys::MORE);
    assert!(!shows_sets_choice(&tracker));
    assert!(tracker.app.document.song().visualizer().is_some());
    press(&mut tracker, &FieldKeys::LESS);
    assert!(shows_sets_choice(&tracker));
    assert!(tracker.app.document.song().visualizer().is_none());
}
