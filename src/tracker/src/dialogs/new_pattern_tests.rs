// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the New pattern dialog: its fields step and clear as a page's do, and a drum's pattern has no scale length.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::limits::MIN_SCALE_LENGTH;
use llamatron_screen_reader::reader::{press, Screen};

use crate::dialogs::new_pattern::NewPatternDialog;
use crate::keybindings::NewPatternDialog as Keys;
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::scenarios::Scenario;

type Chosen = Rc<RefCell<Option<(TrackType, Option<i64>)>>>;

/// The dialog open over the Patterns page, and what its ENTER hands back.
fn new_pattern_dialog() -> (Tracker, Chosen) {
    let mut tracker = Scenario::GROUPED_PATTERNS.on_patterns();
    let chosen: Chosen = Rc::default();
    let answer = Rc::clone(&chosen);
    let then = Box::new(move |_: &mut App, kind: TrackType, length: Option<i64>| {
        *answer.borrow_mut() = Some((kind, length));
    });
    tracker.app.show_dialog(Box::new(NewPatternDialog::new(then)));
    tracker.process_requests();
    (tracker, chosen)
}

fn scale_length(tracker: &Tracker) -> Option<String> {
    Screen::of(tracker).value_beside(labels::MSG_SCALE_LENGTH_LABEL)
}

#[test]
fn a_drums_scale_length_is_blocked_and_its_pattern_has_none() {
    let (mut tracker, chosen) = new_pattern_dialog();
    tracker.press(keys::DOWN);
    press(&mut tracker, &Keys::MORE);
    tracker.press(keys::UP);
    assert_eq!(scale_length(&tracker).as_deref(), Some(marks::MSG_BLOCKED_CELL));
    press(&mut tracker, &Keys::LESS);
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(
        scale_length(&tracker).as_deref(),
        Some(marks::MSG_BLOCKED_CELL),
        "neither a step nor Bksp reaches it"
    );
    press(&mut tracker, &Keys::OK);
    assert_eq!(*chosen.borrow(), Some((TrackType::Drum, None)));
}

#[test]
fn backspace_leaves_the_scale_length_to_any_and_steps_up_from_there() {
    let (mut tracker, chosen) = new_pattern_dialog();
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(scale_length(&tracker).as_deref(), Some(marks::MSG_ANY_SCALE_LENGTH));
    press(&mut tracker, &Keys::MORE);
    assert_eq!(
        scale_length(&tracker),
        Some(MIN_SCALE_LENGTH.to_string()),
        "the shortest follows any"
    );
    press(&mut tracker, &Keys::LESS);
    press(&mut tracker, &Keys::OK);
    assert_eq!(*chosen.borrow(), Some((TrackType::Normal, None)));
}
