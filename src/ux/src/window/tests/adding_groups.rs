// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person adds a group of patterns with the sidebar's Add Group: the name asked, the group made empty under its
//! own heading, the pattern under the cursor left where it was, a name another group has or the reserved name refused,
//! one undo taking it back, and a pattern dragged onto the new heading joining it.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::shown::{section_heading, SectionState};
use llamatron_strings::text::errors::{ERR_NAME_IN_USE, ERR_NAME_RESERVED};
use llamatron_strings::text::messages::MSG_NEW_GROUP_PROMPT;
use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;
use llamatron_strings::{fill, named};

use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};

/// A pattern of the tests' set, the group it stands in, and the name of the group added.
mod test_names {
    pub(super) const SELECTED: &str = "pushes";
    pub(super) const OWN_GROUP: &str = "chords";
    pub(super) const ADDED: &str = "fills";
}
use test_names::{ADDED, OWN_GROUP, SELECTED};

const UNDO_KEY: Key = Key::Control('z');

/// The set as the tests see it.
fn setlist(reader: &UiDescriptionReader) -> Setlist {
    reader.window().session.document.setlist().clone()
}

/// The Patterns list shown, the sidebar's cursor on a pattern of a group by a click.
fn on_selected_pattern() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(SELECTED, UiClickCount::Single));
    reader
}

/// The foot's Add Group pressed, as the page sends its button, and a name typed into the box it asks with, then
/// ENTER.
fn add_group(reader: &mut UiDescriptionReader, name: &str) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::AddGroup }));
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_GROUP_PROMPT), "the new group's name asked");
    assert!(reader.type_in_box(name));
    reader.press(Key::Enter);
}

/// The place of a group's heading in the sidebar's list.
fn heading(group: &str) -> Focus {
    Focus::Group(ListGroupKind::Named(group.to_string()))
}

/// Add Group makes an empty group by the name typed, shown under its own open heading with the cursor on it and no
/// pattern under it; the pattern the cursor was on stays in its group; one undo takes the group away.
#[test]
fn add_group_makes_an_empty_group_under_its_heading_and_leaves_the_selected_pattern_alone() {
    let mut reader = on_selected_pattern();
    let before = setlist(&reader);
    add_group(&mut reader, ADDED);
    let set = setlist(&reader);
    assert!(set.pattern_groups().iter().any(|group| group == ADDED), "{:?}", set.pattern_groups());
    assert!(set.patterns_in(Some(ADDED)).is_empty(), "the new group is empty");
    assert_eq!(set.pattern_group(SELECTED), Some(ListGroupKind::Named(OWN_GROUP.to_string())));
    assert_eq!(reader.sidebar_cursor(), Some(heading(ADDED)), "the cursor on its heading");
    let rows = reader.sidebar_rows();
    let at = rows.iter().position(|row| *row == section_heading(ADDED, SectionState::Open));
    assert!(at.is_some(), "its heading shows: {rows:?}");
    let next = at.and_then(|at| rows.get(at + 1)).cloned().unwrap_or_default();
    assert!(set.pattern(&next).is_none(), "no pattern stands under it: {rows:?}");
    reader.press(UNDO_KEY);
    assert_eq!(setlist(&reader), before, "one undo takes the group away");
}

/// Add Group refuses a name another group has, in any capitals, saying so, and adds nothing.
#[test]
fn add_group_refuses_a_name_another_group_has() {
    let mut reader = on_selected_pattern();
    let before = setlist(&reader);
    let taken = OWN_GROUP.to_uppercase();
    add_group(&mut reader, &taken);
    let said = named(ERR_NAME_IN_USE, &[(fill::NAME, taken.as_str().into())]);
    let status = reader.status().cloned();
    assert!(status.as_ref().is_some_and(|status| status.is_refusal), "{status:?}");
    assert_eq!(status.map(|status| status.text), Some(said));
    assert_eq!(setlist(&reader), before, "nothing added");
}

/// Add Group refuses the name of the patterns in no group, whose heading the list keeps for them, in the user's words:
/// "the name (ungrouped) is reserved" (3403 A); and in any capitals.
#[test]
fn add_group_refuses_the_reserved_name() {
    let mut reader = on_selected_pattern();
    let before = setlist(&reader);
    add_group(&mut reader, MSG_WINDOW_UNGROUPED);
    let said = named(ERR_NAME_RESERVED, &[(fill::NAME, MSG_WINDOW_UNGROUPED.into())]);
    assert_eq!(reader.status().map(|status| status.text.clone()), Some(said));
    reader.press(Key::Escape);
    add_group(&mut reader, &MSG_WINDOW_UNGROUPED.to_uppercase());
    assert!(reader.status().is_some_and(|status| status.is_refusal), "refused in capitals too");
    assert_eq!(setlist(&reader), before, "nothing added");
}

/// A pattern dragged onto the heading of a group Add Group made joins it, leaving its own group.
#[test]
fn a_pattern_dragged_onto_an_added_groups_heading_joins_it() {
    let mut reader = on_selected_pattern();
    add_group(&mut reader, ADDED);
    let letting_go = reader.carry_sidebar_row(SELECTED, &heading(ADDED)).expect("both shown");
    reader.send(letting_go);
    let set = setlist(&reader);
    assert_eq!(set.patterns_in(Some(ADDED)), [SELECTED]);
    assert_eq!(reader.sidebar_cursor(), Some(Focus::Row(ListRowId::new(SELECTED))));
}
