// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests a list page's Move mode.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_screen_reader::reader::{go_to, press};

use crate::keybindings::{ListPage as ListKeys, MainPage as MainKeys, Page as PageKeys};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;

fn scale_names(tracker: &Tracker) -> Vec<String> {
    let scales = tracker.app.document.setlist().items(SetSectionWords::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

fn move_with(tracker: &mut Tracker, name: &str, arrows: &[&str]) {
    go_to(tracker, &[name]);
    press(tracker, &ListKeys::MOVE);
    for arrow in arrows {
        tracker.press(arrow);
    }
    press(tracker, &ListKeys::DROP);
}

#[test]
fn a_move_whose_first_carry_is_refused_is_an_undo_step_of_its_own() {
    let third = "third";
    let first = "first";
    let fourth = "fourth";
    let second = "second";
    let mut tracker = Scenario::FOUR_SCALES.open();
    press(&mut tracker, &MainKeys::SCALES);
    move_with(&mut tracker, fourth, &[keys::UP]);
    let after_the_move_before = vec![third, fourth, first, second];
    assert_eq!(scale_names(&tracker), after_the_move_before);
    move_with(&mut tracker, third, &[keys::UP, keys::DOWN]);
    assert_eq!(scale_names(&tracker), vec![fourth, third, first, second]);
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(scale_names(&tracker), after_the_move_before);
}
