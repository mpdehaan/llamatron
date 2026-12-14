// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Generators page: its generators and chains in the set's order, moved and sorted, and a generator in use
//! deleted after asking.
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::setlist::Setlist;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_session::document::list_edits::generator_label;

use super::*;
use crate::keybindings::{
    ChoiceDialog as ChoiceKeys, ConfirmDialog as ConfirmKeys, Page as PageKeys,
    PromptDialog as PromptKeys,
};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names;

/// The scenario's generator named with a capital, which a sort by name puts among the others.
const BOUNCE: &str = "Bounce";

fn mixed_kinds_page() -> Tracker {
    Scenario::MIXED_KINDS.on_generators()
}

/// The generators and chains the page shows, top to bottom.
fn listed(tracker: &Tracker) -> Vec<&'static str> {
    let screen = Screen::of(tracker);
    let line_of = |name: &str| screen.place_of(&format!(" {name} ")).map(|(line, _)| line);
    let mut names = [test_names::ALPHA, BOUNCE, test_names::CLIMB, test_names::ZIP]
        .into_iter()
        .filter(|name| line_of(name).is_some())
        .collect::<Vec<_>>();
    names.sort_by_key(|name| line_of(name));
    names
}

#[test]
fn the_page_lists_every_generator_in_the_sets_order_with_its_kind() {
    let tracker = mixed_kinds_page();
    let screen = Screen::of(&tracker);
    let arpeggiator = generator_label(generators::ARP);
    let expected = [
        (test_names::ZIP, arpeggiator),
        (BOUNCE, arpeggiator),
        (test_names::CLIMB, generator_label(generators::DRIFT)),
        (test_names::ALPHA, labels::MSG_CHAIN_LABEL),
    ];
    let mut line_above = None;
    for (name, kind) in expected {
        let row = screen.row_with(name).expect("each generator has a row");
        assert!(row.contains(kind), "the row of {name} names its kind, {kind}");
        let line = screen.place_of(name).map(|(line, _)| line);
        assert!(line > line_above, "{name} comes after the generator before it in the file");
        line_above = line;
    }
    let new_row = screen.place_of(marks::MSG_NEW_ROW).map(|(line, _)| line);
    assert!(new_row > line_above, "the + row comes last");
}

#[test]
fn a_generator_carried_down_passes_the_row_below_of_another_kind_and_one_undo_puts_it_back() {
    let mut tracker = mixed_kinds_page();
    let before = listed(&tracker);
    go_to(&mut tracker, &[BOUNCE]);
    assert!(Screen::of(&tracker).has_key(&Keys::MOVE), "a generator moves");
    press(&mut tracker, &Keys::MOVE);
    tracker.press(keys::DOWN);
    press(&mut tracker, &Keys::DROP);
    assert_eq!(listed(&tracker), [test_names::ZIP, test_names::CLIMB, BOUNCE, test_names::ALPHA]);
    let cursor_row = Screen::of(&tracker).cursor_row().unwrap_or_default().to_string();
    assert!(cursor_row.contains(BOUNCE), "the cursor stays on what it carried: {cursor_row}");
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(listed(&tracker), before, "one undo puts it back");
}

#[test]
fn sort_puts_every_generator_and_chain_in_name_order_for_good() {
    let mut tracker = mixed_kinds_page();
    assert!(Screen::of(&tracker).has_key(&Keys::SORT), "generators sort");
    press(&mut tracker, &Keys::SORT);
    let sorted = [test_names::ALPHA, BOUNCE, test_names::CLIMB, test_names::ZIP];
    assert_eq!(listed(&tracker), sorted);
    let saved =
        Setlist::read_text(&tracker.app.session.document.file_text()).expect("the saved set reads");
    let order: Vec<String> =
        saved.generators_in_order().into_iter().map(|(name, _)| name).collect();
    assert_eq!(order, sorted, "the saved set keeps the order");
}

#[test]
fn a_renamed_generator_keeps_its_row_and_the_cursor() {
    let renamed = "zap";
    let mut tracker = mixed_kinds_page();
    go_to(&mut tracker, &[BOUNCE]);
    press(&mut tracker, &Keys::RENAME);
    for _ in BOUNCE.chars() {
        press(&mut tracker, &PromptKeys::ERASE);
    }
    for character in renamed.chars() {
        tracker.press(&character.to_string());
    }
    press(&mut tracker, &PromptKeys::DONE);
    let screen = Screen::of(&tracker);
    let line_of = |name: &str| screen.place_of(&format!(" {name} ")).map(|(line, _)| line);
    assert!(line_of(test_names::ZIP) < line_of(renamed), "it stays below the row above it");
    assert!(line_of(renamed) < line_of(test_names::CLIMB), "and above the row below it");
    assert!(screen.cursor_row().is_some_and(|row| row.contains(renamed)), "the cursor stays on it");
}

#[test]
fn deleting_a_generator_in_use_asks_lists_its_uses_and_takes_it_out_of_them() {
    let mut tracker = mixed_kinds_page();
    tracker.app.session.document.change_set(|setlist| {
        let chain = setlist.chain_mut(test_names::ALPHA).expect("the scenario's chain");
        chain.add_step(generators::ARP, test_names::ZIP);
    });
    go_to(&mut tracker, &[test_names::ZIP]);
    press(&mut tracker, &Keys::DELETE);
    let screen = Screen::of(&tracker);
    assert!(screen.dialog_shows(messages::MSG_TAKEN_OUT_OF), "the question lists the uses");
    assert!(screen.dialog_shows(test_names::ALPHA), "the chain that uses it is listed");
    press(&mut tracker, &ConfirmKeys::ANSWER);
    assert!(!listed(&tracker).contains(&test_names::ZIP), "YES deletes it");
    let chain =
        tracker.app.session.document.setlist().chain(test_names::ALPHA).expect("the chain stays");
    assert!(chain.steps().is_empty(), "and takes it out of the chain");
}

#[test]
fn the_cursor_is_on_a_generator_made_here_after_coming_back() {
    let mut tracker = mixed_kinds_page();
    let section = generator_kinds()[0].section;
    let names_before = tracker.app.session.document.names_of(section);
    press(&mut tracker, &Keys::ADD);
    press(&mut tracker, &ChoiceKeys::CHOOSE);
    press(&mut tracker, &Keys::BACK);
    let names_after = tracker.app.session.document.names_of(section);
    let made = names_after
        .iter()
        .find(|name| !names_before.contains(name))
        .expect("the first kind offered has a new generator");
    let screen = Screen::of(&tracker);
    let cursor_row = screen.cursor_row().expect("the list has a cursor");
    assert!(
        cursor_row.contains(made.as_str()),
        "the cursor is on {made}, the generator made: {cursor_row}"
    );
}
