// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests a list page's Move mode.

use llamatron_names::file_format::Section;
use llamatron_names::keys;

use crate::keybindings::{ListPage as ListKeys, MainPage as MainKeys, Page as PageKeys};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_to, press};

fn instrument_names(tracker: &Tracker) -> Vec<String> {
    let instruments = tracker.app.document.setlist().items(Section::INSTRUMENTS);
    instruments.iter().map(|(name, _)| name.clone()).collect()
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
    let sampled = "sampled";
    let away = "away";
    let here = "here";
    let unused = "unused";
    let mut tracker = Scenario::FOUR_INSTRUMENTS.open();
    press(&mut tracker, &MainKeys::INSTRUMENTS);
    move_with(&mut tracker, here, &[keys::UP]);
    let after_the_move_before = vec![sampled, here, away, unused];
    assert_eq!(instrument_names(&tracker), after_the_move_before);
    move_with(&mut tracker, sampled, &[keys::UP, keys::DOWN]);
    assert_eq!(
        instrument_names(&tracker),
        vec![here, sampled, away, unused]
    );
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(instrument_names(&tracker), after_the_move_before);
}
