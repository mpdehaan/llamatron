// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `notes_page`.

use super::*;
use crate::keybindings::ConfirmDialog as ConfirmKeys;
use crate::keys::shown::first_key;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

/// Bksp on the Notes page asks "Delete all of the notes?", starting on NO; YES clears them.
#[test]
fn clearing_the_notes_asks_first() {
    let mut tracker = Scenario::GRAB_FROM_THE_LEAD.open();
    let editing = false;
    let page = NotesPage::new(&tracker.app, editing);
    tracker.app.show_page(Box::new(page));
    tracker.settle();
    tracker.press(first_key(&Keys::CLEAR));
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(messages::MSG_CLEAR_NOTES_TITLE), "{title}");
    assert!(
        !stored_text(&tracker.app).is_empty(),
        "nothing cleared before the answer"
    );
    tracker.press(first_key(&ConfirmKeys::SELECT));
    tracker.press(first_key(&ConfirmKeys::ANSWER));
    assert!(stored_text(&tracker.app).is_empty());
}
