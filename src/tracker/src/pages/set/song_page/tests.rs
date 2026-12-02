// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `song_page`.

use llamatron_model::objects::setlist::Setlist;

use super::*;
use crate::document::Document;
use crate::fields::field_page::FieldPage;
use crate::keybindings::FieldPage as FieldKeys;
use crate::keys::shown::first_key;
use crate::testing::screen_reader::{move_cursor_to, Screen};
use crate::ui::app::Tracker;

/// A song of two tracks, bass and lead, and one scene, never saved.
const TWO_TRACK_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/two_track_set.yml");

/// ENTER on the Song page's Export button starts the export as Ctrl+X does: a set never saved is asked to be saved
/// first.
#[test]
fn enter_on_the_export_button_starts_the_export() {
    let setlist = Setlist::read_text(TWO_TRACK_SET).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker.app.show_page(Box::new(FieldPage::new(SongPage)));
    tracker.settle();
    assert!(move_cursor_to(&mut tracker, &[labels::PageName::EXPORT]));
    tracker.press(first_key(&FieldKeys::ENTER));
    assert_eq!(
        Screen::of(&tracker).dialog_title().as_deref(),
        Some(messages::MSG_SAVE_BEFORE_EXPORT_TITLE)
    );
}
