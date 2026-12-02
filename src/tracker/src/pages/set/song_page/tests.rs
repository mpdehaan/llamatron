// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `song_page`.

use llamatron_model::schema::tables::file_format::SongSetting;

use super::*;
use crate::document::settings::song_text;
use crate::keybindings::FieldPage as FieldKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{move_cursor_to, Screen};

/// ENTER on the Song page's Export button starts the export as Ctrl+X does: a set never saved is asked to be saved
/// first.
#[test]
fn enter_on_the_export_button_starts_the_export() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    assert!(move_cursor_to(&mut tracker, &[labels::PageName::EXPORT]));
    tracker.press(first_key(&FieldKeys::ENTER));
    assert_eq!(
        Screen::of(&tracker).dialog_title().as_deref(),
        Some(messages::MSG_SAVE_BEFORE_EXPORT_TITLE)
    );
}

/// On the Song page's Visualizer, `]` steps from the set's choice to a mode, which the song then holds, and `[` steps
/// back to the set's choice, which leaves the song holding none of its own.
#[test]
fn stepping_the_visualizer_back_to_the_sets_choice_leaves_the_songs_own_out() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    let label = labels::MSG_VISUALIZER_LABEL;
    let sets_choice = labels::MSG_SETS_VISUALIZER_CHOICE;
    let shows_sets_choice = |tracker: &Tracker| {
        let value = Screen::of(tracker).value_at_cursor(label);
        value.is_some_and(|value| value.starts_with(sets_choice))
    };
    assert!(move_cursor_to(&mut tracker, &[label]));
    assert!(shows_sets_choice(&tracker));
    tracker.press(first_key(&FieldKeys::MORE));
    assert!(!shows_sets_choice(&tracker));
    assert!(song_text(tracker.app.document.song(), SongSetting::VISUALIZER).is_some());
    tracker.press(first_key(&FieldKeys::LESS));
    assert!(shows_sets_choice(&tracker));
    assert!(song_text(tracker.app.document.song(), SongSetting::VISUALIZER).is_none());
}
