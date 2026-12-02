// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `notes_page`.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::test_names;

use super::*;
use crate::document::Document;
use crate::keybindings::ConfirmDialog as ConfirmKeys;
use crate::keys::shown::first_key;
use crate::testing::screen_reader::Screen;
use crate::ui::app::Tracker;

/// Bksp on the Notes page asks "Delete all of the notes?", starting on NO; YES clears them.
#[test]
fn clearing_the_notes_asks_first() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/grab_into_a_circle.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let mut tracker = Tracker::new(Document::new(
        Setlist::read_text(&text).expect(test_names::VALID),
        None,
    ));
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
