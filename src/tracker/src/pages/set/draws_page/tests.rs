// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `draws_page`.

use super::*;
use crate::keybindings::FieldPage as FieldKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::screen::drawing::SELECTED_MARK;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

/// On a slot of the strip, Space opens the typing prompt as ENTER does.
#[test]
fn space_types_into_a_slot_as_enter_does() {
    let mut tracker = Scenario::ONE_DRAW_STEPPING.on_draws();
    let on_strip = |tracker: &Tracker| Screen::of(tracker).has_key(&Keys::TYPE_SLOT);
    let most_presses = 60;
    for _ in 0..most_presses {
        if on_strip(&tracker) {
            break;
        }
        // A closed section's heading is opened, as a person opens it to reach its fields.
        let closed_heading = format!("{}+", SELECTED_MARK);
        let screen = Screen::of(&tracker);
        let heading = screen
            .cursor_row()
            .is_some_and(|row| row.starts_with(&closed_heading));
        tracker.press(if heading {
            first_key(&FieldKeys::ENTER)
        } else {
            llamatron_names::keys::DOWN
        });
    }
    assert!(on_strip(&tracker), "the cursor reaches the strip");
    let pages = tracker.depth();
    tracker.press(llamatron_names::keys::SPACE);
    assert_eq!(tracker.depth(), pages + 1, "Space opens the prompt");
}
