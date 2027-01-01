// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person deletes patterns in their window: a pattern no clip plays goes at once; a pattern clips play is asked
//! about first, the question counting the clips, Delete taking it out of them; Bksp on a group's row asks to delete every
//! pattern of the group, warning of the clips they play in; and the cursor is then on the next pattern, else the one
//! before.

use llamatron_model::objects::setlist::uses::{clips_playing, counted};
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;
use llamatron_strings::text::legends::{MSG_PATTERN_GROUP_WHAT, MSG_PATTERN_WHAT};
use llamatron_strings::text::messages::{
    MSG_CLIPS_COUNTED, MSG_DELETE_PATTERN_TITLE, MSG_DELETE_QUESTION, MSG_GROUP_USED_IN_CLIPS,
    MSG_USED_IN,
};
use llamatron_strings::text::window::{ActionTitle, MSG_NEW_PATTERN_BUTTON};
use llamatron_strings::{fill, named};

use crate::testing::constants::{ADD_KEY, UNDO_KEY};
use crate::testing::patterns::UiTilePart;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// A group of the tests' set's patterns, and the names of patterns and a group these tests add.
mod test_names {
    pub(super) const GROUP: &str = "chords";
    pub(super) const FIRST_ADDED: &str = "spare a";
    pub(super) const SECOND_ADDED: &str = "spare b";
    pub(super) const LAST_ADDED: &str = "spare c";
    pub(super) const NEW_GROUP: &str = "spares";
    /// The row of the patterns in no group.
    pub(super) const UNGROUPED: &str = "UNGROUPED";
}
use test_names::{FIRST_ADDED, GROUP, LAST_ADDED, NEW_GROUP, SECOND_ADDED, UNGROUPED};
/// The list's key that adds a group.
const ADD_GROUP_KEY: Key = Key::Control('j');

pub(super) fn setlist(reader: &UiDescriptionReader) -> &Setlist {
    reader.window().session.document.setlist()
}

/// The window of the patterns open, every pattern shown.
fn patterns_reader() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.open_patterns();
    reader
}

/// Add a pattern of a name by Ctrl+N, which nothing plays.
pub(super) fn add_pattern(reader: &mut UiDescriptionReader, name: &str) {
    reader.press(ADD_KEY);
    reader.type_in_box(name);
    reader.press(Key::Enter);
}

/// The first pattern of the window that a clip plays, with how many clips play it.
fn played_pattern(reader: &UiDescriptionReader) -> (String, usize) {
    let set = setlist(reader);
    let played = reader.tiles().into_iter().find_map(|name| {
        let clips = clips_playing(set, std::slice::from_ref(&name));
        (clips > 0).then_some((name, clips))
    });
    played.expect("a clip of the tests' set plays a pattern")
}

/// The line that asks whether to delete a thing of a kind, by the words for one of the kind and its name.
fn question(kind: &str, name: &str) -> String {
    let what = named(kind, &[(fill::NAME, name.into())]);
    named(MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())])
}

/// Bksp on a pattern no clip plays deletes it at once, asking nothing, as one undo step.
#[test]
fn bksp_on_a_pattern_no_clip_plays_deletes_it_without_a_question_as_one_undo_step() {
    let mut reader = patterns_reader();
    add_pattern(&mut reader, FIRST_ADDED);
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(PageName::PATTERNS), "nothing asked");
    assert!(setlist(&reader).pattern(FIRST_ADDED).is_none(), "the pattern is deleted");
    reader.press(UNDO_KEY);
    assert!(setlist(&reader).pattern(FIRST_ADDED).is_some(), "one undo brings it back");
}

/// Bksp on a pattern clips play asks first, naming it, its second line counting the clips; Delete deletes it and takes
/// it out of every clip, as one undo step.
#[test]
fn bksp_on_a_pattern_clips_play_asks_counting_its_clips_and_yes_takes_it_out_of_them() {
    let mut reader = patterns_reader();
    let (played, clips) = played_pattern(&reader);
    reader.click_tile(&played, UiTilePart::Picture, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(MSG_DELETE_PATTERN_TITLE));
    let uses = counted(clips, MSG_CLIPS_COUNTED);
    let line = named(MSG_USED_IN, &[(fill::USES, uses.as_str().into())]);
    assert_eq!(reader.subwindow_rows(), [question(MSG_PATTERN_WHAT, &played), line]);
    reader.press(Key::Enter);
    let names = std::slice::from_ref(&played);
    assert!(setlist(&reader).pattern(&played).is_none(), "Delete deletes the pattern");
    assert_eq!(clips_playing(setlist(&reader), names), 0, "no clip plays it");
    assert_eq!(setlist(&reader).check_references(), Ok(()), "nothing names it");
    reader.press(UNDO_KEY);
    assert!(setlist(&reader).pattern(&played).is_some(), "one undo brings it back");
    assert_eq!(clips_playing(setlist(&reader), names), clips, "with its clips");
}

/// ESC on the question about a pattern clips play deletes nothing.
#[test]
fn esc_on_the_question_about_a_pattern_clips_play_deletes_nothing() {
    let mut reader = patterns_reader();
    let (played, _) = played_pattern(&reader);
    reader.click_tile(&played, UiTilePart::Picture, UiClickCount::Single);
    let before = setlist(&reader).clone();
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(MSG_DELETE_PATTERN_TITLE), "asked first");
    reader.press(Key::Escape);
    assert_eq!(*setlist(&reader), before, "the set stays as it was");
}

/// Bksp on a group's row asks to delete the group, naming it, warning of the clips its patterns play in; Delete deletes
/// every pattern of the group, taking each out of its clips, as one undo step.
#[test]
fn bksp_on_a_groups_row_asks_warning_of_its_clips_and_yes_deletes_its_patterns() {
    let mut reader = patterns_reader();
    reader.click_pattern_row(GROUP, UiClickCount::Single);
    let patterns = setlist(&reader).patterns_in(Some(GROUP));
    let clips = clips_playing(setlist(&reader), &patterns);
    assert!(clips > 0, "the group's patterns play in clips");
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(ActionTitle::DELETE_GROUP));
    let warning = counted(clips, MSG_GROUP_USED_IN_CLIPS);
    assert_eq!(reader.subwindow_rows(), [question(MSG_PATTERN_GROUP_WHAT, GROUP), warning]);
    reader.press(Key::Enter);
    assert!(setlist(&reader).patterns_in(Some(GROUP)).is_empty(), "Delete deletes its patterns");
    assert_eq!(clips_playing(setlist(&reader), &patterns), 0, "no clip plays them");
    assert!(!setlist(&reader).pattern_groups().iter().any(|group| group == GROUP));
    reader.press(UNDO_KEY);
    assert_eq!(setlist(&reader).patterns_in(Some(GROUP)), patterns, "one undo brings them back");
}

/// Bksp on the row of a group no clip plays, just added, asks without a warning; ESC deletes nothing.
#[test]
fn bksp_on_a_group_no_clip_plays_asks_without_a_warning_and_esc_deletes_nothing() {
    let mut reader = patterns_reader();
    reader.press(ADD_GROUP_KEY);
    reader.type_in_box(NEW_GROUP);
    reader.press(Key::Enter);
    let before = setlist(&reader).clone();
    reader.press(Key::Backspace);
    let asked = question(MSG_PATTERN_GROUP_WHAT, NEW_GROUP);
    assert_eq!(reader.subwindow_rows(), [asked], "the question, and no warning");
    reader.press(Key::Escape);
    assert_eq!(*setlist(&reader), before, "the set stays as it was");
}

#[test]
fn a_deleted_pattern_gives_the_cursor_to_the_next_else_to_the_one_before() {
    let mut reader = patterns_reader();
    reader.click_pattern_row(UNGROUPED, UiClickCount::Single);
    for added in [FIRST_ADDED, SECOND_ADDED, LAST_ADDED] {
        add_pattern(&mut reader, added);
    }
    assert_eq!(reader.tiles(), [FIRST_ADDED, SECOND_ADDED, LAST_ADDED]);
    reader.click_tile(SECOND_ADDED, UiTilePart::Picture, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert_eq!(reader.tile_under_cursor(), Some(LAST_ADDED), "the next one");
    reader.press(Key::Backspace);
    assert_eq!(reader.tile_under_cursor(), Some(FIRST_ADDED), "the one before");
    reader.press(Key::Backspace);
    reader.arrow_to(Key::Left, UNGROUPED);
    reader.arrow_to(Key::Right, MSG_NEW_PATTERN_BUTTON);
}
