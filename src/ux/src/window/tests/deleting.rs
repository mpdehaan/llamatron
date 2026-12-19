// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person deletes in the sidebar's lists: a pattern no clip plays goes at once (3456); a pattern clips play is
//! asked about first, the question counting the clips, YES taking it out of them (3455 A); Bksp on a group's heading
//! asks to delete every pattern of the group, warning of the clips they play in; and the cursor then stands on the
//! next row, else the row before, else the foot's Add.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::uses::{clips_playing, counted};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::ListRowId;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::shown::{section_heading, SectionState};
use llamatron_strings::text::legends::MSG_PATTERN_WHAT;
use llamatron_strings::text::messages::{
    MSG_DELETE_GROUP_QUESTION, MSG_DELETE_QUESTION, MSG_GROUP_USED_IN_CLIPS, MSG_USED_IN_CLIPS,
};
use llamatron_strings::{fill, named};

use crate::testing::constants::UNDO_KEY;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// A group of the tests' set's patterns, and the names of patterns and a group these tests add.
mod test_names {
    pub(super) const GROUP: &str = "chords";
    pub(super) const FIRST_ADDED: &str = "spare a";
    pub(super) const SECOND_ADDED: &str = "spare b";
    pub(super) const NEW_GROUP: &str = "spares";
}
use test_names::{FIRST_ADDED, GROUP, NEW_GROUP, SECOND_ADDED};
/// The list's keys that add an item and put a pattern in a group.
const ADD_KEY: Key = Key::Character('a');
const GROUP_KEY: Key = Key::Character('g');

/// The set as the window holds it.
fn setlist(reader: &UiDescriptionReader) -> &Setlist {
    reader.window().session.document.setlist()
}

/// The Patterns list shown, the sidebar's cursor on the first pattern of the group by a click.
fn patterns_reader() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let first = setlist(&reader).patterns_in(Some(GROUP)).first().cloned();
    assert!(reader.click(&first.expect("the group holds a pattern"), UiClickCount::Single));
    reader
}

/// A pattern of a name added by A, in no group, nothing playing it, then its row clicked, the keys in the list.
fn add_pattern(reader: &mut UiDescriptionReader, name: &str) {
    reader.press(ADD_KEY);
    assert!(reader.type_in_box(name), "A asks the new pattern's name");
    reader.press(Key::Enter);
    assert!(reader.click(name, UiClickCount::Single), "{:?}", reader.sidebar_rows());
}

/// The first pattern of the list that a clip plays, with how many clips play it.
fn played_pattern(reader: &UiDescriptionReader) -> (String, usize) {
    let set = setlist(reader);
    let played = reader.sidebar_rows().into_iter().find_map(|name| {
        let clips = clips_playing(set, std::slice::from_ref(&name));
        (clips > 0).then_some((name, clips))
    });
    played.expect("a clip of the tests' set plays a pattern")
}

/// The question deleting a pattern asks, naming it.
fn pattern_question(name: &str) -> String {
    let what = named(MSG_PATTERN_WHAT, &[(fill::NAME, name.into())]);
    named(MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())])
}

/// The question deleting a group asks, naming it.
fn group_question(group: &str) -> String {
    named(MSG_DELETE_GROUP_QUESTION, &[(fill::NAME, group.into())])
}

/// Bksp on a pattern no clip plays deletes it at once, asking nothing, as one undo step.
#[test]
fn bksp_on_a_pattern_no_clip_plays_deletes_it_without_a_question_as_one_undo_step() {
    let mut reader = patterns_reader();
    add_pattern(&mut reader, FIRST_ADDED);
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), None, "nothing asked");
    assert!(setlist(&reader).pattern(FIRST_ADDED).is_none(), "the pattern is deleted");
    reader.press(UNDO_KEY);
    assert!(setlist(&reader).pattern(FIRST_ADDED).is_some(), "one undo brings it back");
}

/// Bksp on a pattern clips play asks first, naming it, its second line counting the clips; YES deletes it and takes
/// it out of every clip, as one undo step.
#[test]
fn bksp_on_a_pattern_clips_play_asks_counting_its_clips_and_yes_takes_it_out_of_them() {
    let mut reader = patterns_reader();
    let (played, clips) = played_pattern(&reader);
    assert!(reader.click(&played, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(pattern_question(&played).as_str()));
    assert_eq!(reader.subwindow_rows(), [counted(clips, MSG_USED_IN_CLIPS)]);
    reader.press(Key::Enter);
    let names = std::slice::from_ref(&played);
    assert!(setlist(&reader).pattern(&played).is_none(), "YES deletes the pattern");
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
    assert!(reader.click(&played, UiClickCount::Single));
    let before = setlist(&reader).clone();
    reader.press(Key::Backspace);
    assert!(reader.subwindow_title().is_some(), "asked first");
    reader.press(Key::Escape);
    assert_eq!(*setlist(&reader), before, "the set stays as it was");
}

/// Bksp on a group's heading asks to delete the group, naming it, warning of the clips its patterns play in; YES
/// deletes every pattern of the group, taking each out of its clips, as one undo step.
#[test]
fn bksp_on_a_groups_heading_asks_warning_of_its_clips_and_yes_deletes_its_patterns() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(&section_heading(GROUP, SectionState::Open), UiClickCount::Single));
    let patterns = setlist(&reader).patterns_in(Some(GROUP));
    let clips = clips_playing(setlist(&reader), &patterns);
    assert!(clips > 0, "the group's patterns play in clips");
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(group_question(GROUP).as_str()));
    assert_eq!(reader.subwindow_rows(), [counted(clips, MSG_GROUP_USED_IN_CLIPS)]);
    reader.press(Key::Enter);
    assert!(setlist(&reader).patterns_in(Some(GROUP)).is_empty(), "YES deletes its patterns");
    assert_eq!(clips_playing(setlist(&reader), &patterns), 0, "no clip plays them");
    assert!(!setlist(&reader).pattern_groups().iter().any(|group| group == GROUP));
    reader.press(UNDO_KEY);
    assert_eq!(setlist(&reader).patterns_in(Some(GROUP)), patterns, "one undo brings them back");
}

/// Bksp on the heading of a group no clip plays asks without a warning; ESC deletes nothing.
#[test]
fn bksp_on_a_group_no_clip_plays_asks_without_a_warning_and_esc_deletes_nothing() {
    let mut reader = patterns_reader();
    add_pattern(&mut reader, FIRST_ADDED);
    reader.press(GROUP_KEY);
    let new_group_row = reader.subwindow_rows().last().cloned().expect("G offers a new group");
    assert!(reader.click_subwindow_row(&new_group_row));
    assert!(reader.type_in_box(NEW_GROUP), "a new group's name is asked");
    reader.press(Key::Enter);
    assert!(reader.click(&section_heading(NEW_GROUP, SectionState::Open), UiClickCount::Single));
    let before = setlist(&reader).clone();
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(group_question(NEW_GROUP).as_str()));
    assert!(reader.subwindow_rows().is_empty(), "no warning: {:?}", reader.subwindow_rows());
    reader.press(Key::Escape);
    assert_eq!(*setlist(&reader), before, "the set stays as it was");
}

/// A pattern deleted in the sidebar puts the cursor on the next pattern of the list; the list's last deleted puts it
/// on the one before, the keys staying in the list.
#[test]
fn a_deleted_patterns_row_gives_the_cursor_to_the_next_row_else_the_one_before() {
    let mut reader = patterns_reader();
    add_pattern(&mut reader, FIRST_ADDED);
    add_pattern(&mut reader, SECOND_ADDED);
    let patterns = pattern_rows(&reader);
    let at = patterns.iter().position(|row| row == FIRST_ADDED).expect("the first added is shown");
    let expected = [FIRST_ADDED, SECOND_ADDED].map(str::to_string);
    assert_eq!(patterns.get(at..), Some(expected.as_slice()), "the added stand last: {patterns:?}");
    let before_both =
        patterns.get(at - 1).cloned().expect("a pattern stands before the added ones");
    assert!(reader.click(FIRST_ADDED, UiClickCount::Single));
    reader.press(Key::Backspace);
    let next = Focus::Row(ListRowId::new(SECOND_ADDED));
    assert_eq!(reader.sidebar_cursor(), Some(next), "the next row");
    reader.press(Key::Backspace);
    let before = Focus::Row(ListRowId::new(&before_both));
    assert_eq!(reader.sidebar_cursor(), Some(before), "the row before");
    assert_eq!(reader.window().session.navigation.region(), KeyRegion::List);
}

/// The names of the patterns the sidebar's list shows, its groups' headings left out, in its order.
fn pattern_rows(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.as_slice()).unwrap_or_default();
    rows.iter().filter(|row| row.group.is_none()).map(|row| row.name().to_string()).collect()
}

/// The last item of a list deleted puts the keys on the foot's Add.
#[test]
fn the_last_item_of_a_list_deleted_puts_the_keys_on_the_foots_add() {
    let window = UiWindow::on_set(None).expect("a new set opens");
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click_mode("Generators"));
    assert!(reader.sidebar_rows().is_empty(), "a new set has no generators");
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Add }));
    reader.press(Key::Enter);
    let added = reader.sidebar_rows();
    let [generator] = added.as_slice() else { panic!("Add adds one generator: {added:?}") };
    let generator = generator.clone();
    assert!(reader.click(&generator, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert!(reader.sidebar_rows().is_empty(), "Bksp deletes the generator, nothing using it");
    let navigation = &reader.window().session.navigation;
    assert_eq!(navigation.region(), KeyRegion::Foot, "the keys go to the foot");
    assert_eq!(reader.window().bar_action(KeyRegion::Foot), Some(Command::Add));
}
