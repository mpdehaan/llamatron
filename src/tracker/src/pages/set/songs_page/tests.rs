// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `songs_page`.

use super::*;
use crate::keybindings::ConfirmDialog as ConfirmKeys;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_to, press, Screen};

/// On the Songs page, the current song's row offers no Space; another song's does, and Space makes it current,
/// after which its row offers none.
#[test]
fn space_is_offered_on_every_song_but_the_current_one() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let (first, second) = ("first", "second");
    go_to(&mut tracker, &[first]);
    assert!(!Screen::of(&tracker).has_key(&Keys::CURRENT));
    go_to(&mut tracker, &[second]);
    assert!(Screen::of(&tracker).has_key(&Keys::CURRENT));
    press(&mut tracker, &Keys::CURRENT);
    assert_eq!(tracker.app.document.get_current_song_name(), second);
    assert!(!Screen::of(&tracker).has_key(&Keys::CURRENT));
}

/// Deleting a song asks first, with YES selected: ESC is NO, leaving the song and closing the dialog, and ENTER on
/// YES deletes the song.
#[test]
fn esc_on_deleting_a_song_is_no_and_enter_on_yes_deletes_it() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let second = "second";
    go_to(&mut tracker, &[second]);
    press(&mut tracker, &Keys::DELETE);
    let asked = Screen::of(&tracker);
    assert!(asked
        .dialog_title()
        .is_some_and(|title| title.contains(second)));
    press(&mut tracker, &ConfirmKeys::NO);
    let answered_no = Screen::of(&tracker);
    assert_eq!(answered_no.dialog_title(), None);
    assert!(answered_no.shows(second));
    press(&mut tracker, &Keys::DELETE);
    press(&mut tracker, &ConfirmKeys::ANSWER);
    let answered_yes = Screen::of(&tracker);
    assert_eq!(answered_yes.dialog_title(), None);
    assert!(!answered_yes.shows(second), "{:#?}", answered_yes.lines());
}
