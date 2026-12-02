// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of a list page's Move mode, on the Instruments page.

use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::keys;

use crate::keybindings::{ListPage as ListKeys, MainPage as MainKeys, Page as PageKeys};
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::move_cursor_to;

/// The set's instruments by name, in the file's order.
fn instrument_names(tracker: &Tracker) -> Vec<String> {
    let instruments = tracker
        .app
        .document
        .get_setlist()
        .items(Section::INSTRUMENTS);
    instruments.iter().map(|(name, _)| name.clone()).collect()
}

/// Pick up an instrument by its name, press each arrow in turn, and put the instrument down.
fn move_with(tracker: &mut Tracker, name: &str, arrows: &[&str]) {
    assert!(move_cursor_to(tracker, &[name]), "the cursor on {name}");
    tracker.press(first_key(&ListKeys::MOVE));
    for arrow in arrows {
        tracker.press(arrow);
    }
    tracker.press(first_key(&ListKeys::DROP));
}

/// A move is one undo step of its own, though its first arrow carried the row nowhere, against the top of the list:
/// Undo then takes back that move alone, leaving the move before it.
#[test]
fn a_move_whose_first_carry_is_refused_is_an_undo_step_of_its_own() {
    let sampled = "sampled";
    let away = "away";
    let here = "here";
    let unused = "unused";
    let mut tracker = Scenario::FOUR_INSTRUMENTS.open();
    tracker.press(first_key(&MainKeys::INSTRUMENTS));
    move_with(&mut tracker, here, &[keys::UP]);
    let after_the_move_before = vec![sampled, here, away, unused];
    assert_eq!(instrument_names(&tracker), after_the_move_before);
    move_with(&mut tracker, sampled, &[keys::UP, keys::DOWN]);
    assert_eq!(
        instrument_names(&tracker),
        vec![here, sampled, away, unused]
    );
    tracker.press(first_key(&PageKeys::UNDO));
    assert_eq!(instrument_names(&tracker), after_the_move_before);
}
