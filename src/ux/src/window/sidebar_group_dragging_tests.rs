// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse on the sidebar's Patterns list, as a person uses it: a pattern dragged onto a group's heading or among the
//! group's patterns joins the group, and under UNGROUPED leaves its own; the heading it would join outlined while it is
//! carried; each drop one undo step.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::shown::{section_heading, SectionState};
use llamatron_strings::text::labels::PageName;

use crate::testing::constants::TEST_SET;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// A pattern of the tests' set, in its group, and another group of the set's.
mod test_names {
    pub(super) const MOVED: &str = "pushes";
    pub(super) const OWN_GROUP: &str = "chords";
    pub(super) const JOINED: &str = "bass";
}
use test_names::{JOINED, MOVED, OWN_GROUP};

/// Why a carry finds both its places: the pattern's row and the place it is carried over are shown.
const BOTH_SHOWN: &str = "the pattern's row and the place are shown";

/// The set as the tests see it.
fn setlist(reader: &UiDescriptionReader) -> Setlist {
    reader.window().session.document.setlist().clone()
}

/// The group of the Patterns list a pattern stands in.
fn group_of(reader: &UiDescriptionReader, pattern: &str) -> Option<ListGroupKind> {
    reader.window().session.document.setlist().pattern_group(pattern)
}

/// A named group of the Patterns list.
fn named(group: &str) -> ListGroupKind {
    ListGroupKind::Named(group.to_string())
}

/// The place of a group's heading in the sidebar's list.
fn heading(group: ListGroupKind) -> Focus {
    Focus::Group(group)
}

/// A pattern's row in the sidebar's list.
fn row(name: &str) -> Focus {
    Focus::Row(ListRowId::new(name))
}

fn undo(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
}

/// The reader on the sidebar's Patterns list of a window, every pattern shown under its group's heading.
fn on_every_pattern_of(window: UiWindow) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click_mode(PageName::PATTERNS));
    assert_eq!(group_of(&reader, MOVED), Some(named(OWN_GROUP)), "the tests' set's pattern");
    reader
}

/// The reader on the sidebar's Patterns list of the tests' set.
fn on_every_pattern() -> UiDescriptionReader {
    on_every_pattern_of(test_window())
}

/// The reader on the sidebar's Patterns list of the tests' set, the first pattern of the joined group taken out of its
/// group, so that the list shows the patterns in none under UNGROUPED; that pattern's name.
fn on_every_pattern_with_one_ungrouped() -> (UiDescriptionReader, String) {
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let ungrouped = document.setlist().patterns_in(Some(JOINED)).first().cloned();
    let ungrouped = ungrouped.expect("the joined group holds a pattern");
    let names = [ungrouped.clone()];
    let changed = document.change_whole_set(|scope, _| {
        scope.setlist.put_in_group(&names, None);
        Ok::<(), ()>(())
    });
    changed.expect("a pattern is taken out of its group");
    document.record_edit();
    let reader = on_every_pattern_of(UiWindow::new(SetSession::new(document)));
    (reader, ungrouped)
}

/// A pattern dragged onto an open group's heading outlines the heading, and let go there joins the group, the list
/// still showing every pattern under its heading and the cursor on the pattern's row.
#[test]
fn a_pattern_dragged_onto_an_open_groups_heading_joins_the_group() {
    let mut reader = on_every_pattern();
    let letting_go = reader.carry_sidebar_row(MOVED, &heading(named(JOINED))).expect(BOTH_SHOWN);
    let outlined = Some((heading(named(JOINED)), LandingKind::Onto));
    assert_eq!(reader.landing(), outlined, "the heading takes the heavy outline");
    reader.send(letting_go);
    assert_eq!(group_of(&reader, MOVED), Some(named(JOINED)));
    assert_eq!(reader.sidebar_cursor(), Some(row(MOVED)), "the cursor on the pattern's row");
    let rows = reader.sidebar_rows();
    let open = section_heading(JOINED, SectionState::Open);
    assert!(rows.contains(&open), "the list still shows the headings: {rows:?}");
}

/// A pattern dragged over a row of another group's pattern outlines that group's heading, and let go there joins it.
#[test]
fn a_pattern_dragged_among_a_groups_patterns_joins_the_group() {
    let mut reader = on_every_pattern();
    let among = setlist(&reader).patterns_in(Some(JOINED)).first().cloned();
    let among = among.expect("the joined group holds a pattern");
    let letting_go = reader.carry_sidebar_row(MOVED, &row(&among)).expect(BOTH_SHOWN);
    let outlined = Some((heading(named(JOINED)), LandingKind::Onto));
    assert_eq!(reader.landing(), outlined, "the group's heading takes the outline, not the row");
    reader.send(letting_go);
    assert_eq!(group_of(&reader, MOVED), Some(named(JOINED)));
}

/// A pattern dragged onto a folded group's heading joins the group, its row folded with the group's, the cursor on the
/// heading.
#[test]
fn a_pattern_dragged_onto_a_folded_groups_heading_joins_the_group() {
    let mut reader = on_every_pattern();
    let open = section_heading(JOINED, SectionState::Open);
    assert!(reader.click_group_mark(&open, UiClickCount::Single));
    let letting_go = reader.carry_sidebar_row(MOVED, &heading(named(JOINED))).expect(BOTH_SHOWN);
    assert_eq!(reader.landing(), Some((heading(named(JOINED)), LandingKind::Onto)));
    reader.send(letting_go);
    assert_eq!(group_of(&reader, MOVED), Some(named(JOINED)));
    assert!(!reader.sidebar_rows().iter().any(|name| name == MOVED), "folded with the group");
    assert_eq!(reader.sidebar_cursor(), Some(heading(named(JOINED))), "the cursor on the heading");
}

/// A pattern dragged onto UNGROUPED's heading, or among the patterns in no group, leaves its group.
#[test]
fn a_pattern_dragged_under_ungrouped_leaves_its_group() {
    let (mut reader, ungrouped) = on_every_pattern_with_one_ungrouped();
    let letting_go =
        reader.carry_sidebar_row(MOVED, &heading(ListGroupKind::Ungrouped)).expect(BOTH_SHOWN);
    assert_eq!(reader.landing(), Some((heading(ListGroupKind::Ungrouped), LandingKind::Onto)));
    reader.send(letting_go);
    assert_eq!(group_of(&reader, MOVED), Some(ListGroupKind::Ungrouped), "out of its group");
    undo(&mut reader);
    assert_eq!(group_of(&reader, MOVED), Some(named(OWN_GROUP)), "back in its group");
    let letting_go = reader.carry_sidebar_row(MOVED, &row(&ungrouped)).expect(BOTH_SHOWN);
    assert_eq!(reader.landing(), Some((heading(ListGroupKind::Ungrouped), LandingKind::Onto)));
    reader.send(letting_go);
    assert_eq!(group_of(&reader, MOVED), Some(ListGroupKind::Ungrouped), "among those in none");
}

/// A pattern dragged onto its own group's heading or among its own group's patterns shows nothing where it would
/// land, and let go there changes nothing and adds no undo step.
#[test]
fn a_pattern_dragged_into_its_own_group_shows_nothing_and_changes_nothing() {
    let mut reader = on_every_pattern();
    let before = setlist(&reader);
    let own = setlist(&reader).patterns_in(Some(OWN_GROUP));
    let other = own.iter().find(|name| *name != MOVED).cloned().expect("a second of its group");
    for over in [heading(named(OWN_GROUP)), row(&other)] {
        let letting_go = reader.carry_sidebar_row(MOVED, &over).expect(BOTH_SHOWN);
        assert!(reader.dragged().is_some(), "the drag is under way over {over:?}");
        assert_eq!(reader.landing(), None, "nothing drawn over {over:?}");
        reader.send(letting_go);
        assert_eq!(setlist(&reader), before, "nothing changed over {over:?}");
    }
    undo(&mut reader);
    assert_eq!(setlist(&reader), before, "no undo step was added");
}

/// ESC while a pattern is dragged over a group's heading puts the drag back, and letting go after changes nothing.
#[test]
fn escape_puts_a_pattern_dragged_over_a_heading_back_and_letting_go_after_changes_nothing() {
    let mut reader = on_every_pattern();
    let before = setlist(&reader);
    let letting_go = reader.carry_sidebar_row(MOVED, &heading(named(JOINED))).expect(BOTH_SHOWN);
    assert!(reader.landing().is_some(), "the drag would land on the heading");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(setlist(&reader), before, "letting go after ESC changes nothing");
}

/// A pattern joined to a group by a drag goes back to its own group by one undo, under its own heading again.
#[test]
fn undo_puts_a_pattern_joined_by_a_drag_back_in_its_own_group() {
    let mut reader = on_every_pattern();
    let before = setlist(&reader);
    let letting_go = reader.carry_sidebar_row(MOVED, &heading(named(JOINED)));
    reader.send(letting_go.expect(BOTH_SHOWN));
    assert_eq!(group_of(&reader, MOVED), Some(named(JOINED)));
    undo(&mut reader);
    assert_eq!(setlist(&reader), before, "one undo step");
    assert_eq!(group_of(&reader, MOVED), Some(named(OWN_GROUP)));
}
