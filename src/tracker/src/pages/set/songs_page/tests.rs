// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `songs_page`.

use super::*;
use crate::keys::shown::first_key;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{move_cursor_to, Screen};

/// On the Songs page, the current song's row offers no Space; another song's does, and Space makes it current,
/// after which its row offers none.
#[test]
fn space_is_offered_on_every_song_but_the_current_one() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let (first, second) = ("first", "second");
    assert!(move_cursor_to(&mut tracker, &[first]));
    assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
    assert!(move_cursor_to(&mut tracker, &[second]));
    assert!(Screen::of(&tracker).offers(&Keys::CURRENT));
    tracker.press(first_key(&Keys::CURRENT));
    assert_eq!(tracker.app.document.get_current_song_name(), second);
    assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
}
