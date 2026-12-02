// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `songs_page`.

use llamatron_model::objects::setlist::Setlist;

use super::*;
use crate::document::Document;
use crate::keys::shown::first_key;
use crate::pages::list_page::ListPage;
use crate::testing::screen_reader::{move_cursor_to, Screen};
use crate::ui::app::Tracker;

/// A set of two songs, first and second, first current.
const TWO_SONGS_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/two_songs_set.yml");

/// On the Songs page, the current song's row offers no Space; another song's does, and Space makes it current,
/// after which its row offers none.
#[test]
fn space_is_offered_on_every_song_but_the_current_one() {
    let setlist = Setlist::read_text(TWO_SONGS_SET).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker.app.show_page(Box::new(ListPage::new(SongsPage)));
    tracker.settle();
    let (first, second) = ("first", "second");
    assert!(move_cursor_to(&mut tracker, &[first]));
    assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
    assert!(move_cursor_to(&mut tracker, &[second]));
    assert!(Screen::of(&tracker).offers(&Keys::CURRENT));
    tracker.press(first_key(&Keys::CURRENT));
    assert_eq!(tracker.app.document.get_current_song_name(), second);
    assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
}
