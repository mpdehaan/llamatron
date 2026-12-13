// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Songs page.

use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_strings::errors;

use super::*;
use crate::keybindings::{ConfirmDialog as ConfirmKeys, PromptDialog as PromptKeys};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;

fn song_names(tracker: &Tracker) -> Vec<String> {
    tracker.app.session.document.setlist().song_names().into_iter().map(str::to_string).collect()
}

/// Renames the song under the cursor to what is typed, erasing its name first.
fn rename_to(tracker: &mut Tracker, typed: &str) {
    press(tracker, &Keys::RENAME);
    for _ in 0..MAX_NAME_LENGTH {
        press(tracker, &PromptKeys::ERASE);
    }
    for character in typed.chars() {
        tracker.press(&character.to_string());
    }
    press(tracker, &PromptKeys::DONE);
}

#[test]
fn a_makes_a_song_at_once_under_a_free_name_with_the_cursor_on_it_and_n_renames_it() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let (first, second, renamed) = ("first", "second", "bridge");
    press(&mut tracker, &Keys::ADD);
    let made = named(
        names::MSG_NUMBERED_NAME,
        &[(fill::BASE, names::MSG_NEW_SONG_WORD.into()), (fill::NUMBER, 1.into())],
    );
    let screen = Screen::of(&tracker);
    assert_eq!(screen.dialog_title(), None);
    assert!(screen.cursor_row().is_some_and(|row| row.contains(&made)), "{:#?}", screen.lines());
    assert_eq!(song_names(&tracker), [first, second, made.as_str()]);
    rename_to(&mut tracker, renamed);
    assert_eq!(song_names(&tracker), [first, second, renamed]);
}

#[test]
fn n_refuses_an_empty_name_or_one_in_use_and_changes_nothing_when_left_as_it_was() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let (first, second, first_in_capitals, nothing) = ("first", "second", "FIRST", "");
    go_to(&mut tracker, &[second]);
    rename_to(&mut tracker, nothing);
    assert_eq!(Screen::of(&tracker).status(), errors::ERR_EMPTY_NAME);
    rename_to(&mut tracker, first_in_capitals);
    let in_use = named(errors::ERR_NAME_IN_USE, &[(fill::NAME, first_in_capitals.into())]);
    assert_eq!(Screen::of(&tracker).status(), in_use);
    press(&mut tracker, &Keys::RENAME);
    press(&mut tracker, &PromptKeys::DONE);
    assert_eq!(song_names(&tracker), [first, second]);
    assert!(!tracker.app.session.document.is_dirty());
}

#[test]
fn space_is_offered_on_every_song_but_the_current_one() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let (first, second) = ("first", "second");
    go_to(&mut tracker, &[first]);
    assert!(!Screen::of(&tracker).has_key(&Keys::CURRENT));
    go_to(&mut tracker, &[second]);
    assert!(Screen::of(&tracker).has_key(&Keys::CURRENT));
    press(&mut tracker, &Keys::CURRENT);
    assert_eq!(tracker.app.session.document.current_song_name(), second);
    assert!(!Screen::of(&tracker).has_key(&Keys::CURRENT));
}

#[test]
fn esc_on_deleting_a_song_is_no_and_enter_on_yes_deletes_it() {
    let mut tracker = Scenario::TWO_SONGS.on_songs();
    let second = "second";
    go_to(&mut tracker, &[second]);
    press(&mut tracker, &Keys::DELETE);
    let asked = Screen::of(&tracker);
    assert!(asked.dialog_title().is_some_and(|title| title.contains(second)));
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
