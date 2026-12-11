// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the pattern editor.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{PatternRowWords, SectionKindWords};
use llamatron_model::schema::tables::pattern_rows::row_label;
use llamatron_screen_reader::reader::{go_down_to_line, press, Screen};
use llamatron_synthesis::constants::file_format::DrumMachine;

use super::*;
use crate::keybindings::{ChoiceDialog, DegreeRow, Page as PageKeys, PatternEditor as EditorKeys};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names;
use crate::testing::test_names::BEAT;

#[test]
fn a_pattern_under_a_scale_of_another_size_says_what_it_was_written_for() {
    let tracker =
        Scenario::PENTATONIC_UNDER_MAJOR.on_clip_pattern(test_names::ONE, test_names::LEAD);
    let scale_length = 5;
    let written_for = named(
        labels::MSG_WRITTEN_FOR,
        &[(fill::SCALE, "".into()), (fill::LENGTH, scale_length.into())],
    );
    let screen = Screen::of(&tracker);
    let written = written_for.trim_start_matches(messages::MSG_LIST_JOIN).trim();
    assert!(screen.shows(written), "{:#?}", screen.lines());
}

#[test]
fn the_grid_reports_its_cursor_and_right_moves_it_along_the_line() {
    let mut tracker = Scenario::ONE_CLIP.on_clip_pattern(test_names::ONE, test_names::LEAD);
    let before = Screen::of(&tracker).cursor_area().expect("the cursor is reported");
    tracker.press(keys::RIGHT);
    let after = Screen::of(&tracker).cursor_area().expect("the cursor is reported");
    assert_eq!(after.top, before.top);
    assert!(after.left > before.left, "{before:?} then {after:?}");
}

#[test]
fn space_and_enter_on_an_empty_drum_note_write_c_as_its_letter_does() {
    let (verse, kick) = (SectionKindWords::VERSE, DrumMachine::KICK);
    for key in [keys::C, keys::SPACE, keys::ENTER] {
        let mut tracker = Scenario::DRUMS_FIRST.on_clip_pattern(verse, kick);
        assert!(Screen::of(&tracker).has_key(&DegreeRow::PLACE));
        tracker.press(key);
        let beat = tracker.app.document.setlist().pattern(BEAT);
        let notes = beat.and_then(|beat| beat.row(PatternRowWords::DEGREE));
        let first = notes.and_then(|notes| notes.first().cloned());
        assert_eq!(first, Some(Data::text(&keys::C.to_uppercase())), "{key}");
        assert!(!Screen::of(&tracker).has_key(&DegreeRow::PLACE));
    }
}

#[test]
fn load_over_is_offered_in_both_views_of_a_pattern() {
    let other = "other";
    let mut tracker = Scenario::REPEATING_CLIP.on_clip_pattern(test_names::ONE, test_names::LEAD);
    let views = 2;
    for _ in 0..views {
        press(&mut tracker, &EditorKeys::LOAD_OVER);
        assert!(Screen::of(&tracker).dialog_shows(other));
        press(&mut tracker, &ChoiceDialog::CANCEL);
        tracker.press(keys::TAB);
    }
}

#[test]
fn n_renames_the_pattern_from_either_view() {
    let mut tracker = Scenario::REPEATING_CLIP.on_clip_pattern(test_names::ONE, test_names::LEAD);
    let views = 2;
    for _ in 0..views {
        press(&mut tracker, &EditorKeys::RENAME);
        let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
        assert!(title.contains(test_names::TUNE), "{title}");
        tracker.press(keys::ESCAPE);
        tracker.press(keys::TAB);
    }
}

fn first_velocity(tracker: &Tracker) -> Option<i64> {
    let pattern = tracker.app.document.setlist().pattern(test_names::TUNE)?;
    pattern.row(PatternRowWords::VELOCITY)?.first()?.as_i64()
}

#[test]
fn a_number_typed_over_the_digit_a_cell_holds_is_an_undo_step_of_its_own() {
    let mut tracker =
        Scenario::PENTATONIC_UNDER_MAJOR.on_clip_pattern(test_names::ONE, test_names::LEAD);
    let one = "1";
    let two = "2";
    let held = 1;
    let typed = 12;
    press(&mut tracker, &EditorKeys::TO_EDITOR);
    let velocity = row_label(PatternRowWords::VELOCITY).to_string();
    go_down_to_line(&mut tracker, &velocity);
    tracker.press(one);
    assert_eq!(first_velocity(&tracker), Some(held));
    // Moving away and back ends the number being typed.
    tracker.press(keys::RIGHT);
    tracker.press(keys::LEFT);
    tracker.press(one);
    tracker.press(two);
    assert_eq!(first_velocity(&tracker), Some(typed));
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(first_velocity(&tracker), Some(held));
}
