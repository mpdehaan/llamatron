// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `generators_page`.

use llamatron_names::{generator_names, test_names};
use llamatron_strings::marks;

use super::*;
use crate::keybindings::ChoiceDialog as ChoiceKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

/// The Generators page open on the set of mixed kinds.
fn mixed_kinds_page() -> Tracker {
    Scenario::MIXED_KINDS.on_generators()
}

/// Every generator is in one list by name, ignoring case, whatever its kind, each row naming its kind, then the + row.
#[test]
fn the_page_lists_every_generator_by_name_with_its_kind() {
    let tracker = mixed_kinds_page();
    let screen = Screen::of(&tracker);
    let arpeggiator = label_of(generator_names::ARP);
    let expected = [
        (test_names::ALPHA, labels::MSG_CHAIN_LABEL),
        ("Bounce", arpeggiator),
        (generator_names::CLIMB, label_of(spec::DRIFT)),
        (test_names::ZIP, arpeggiator),
    ];
    let mut line_above = None;
    for (name, kind) in expected {
        let row = screen.row_with(name).expect("each generator has a row");
        assert!(
            row.contains(kind),
            "the row of {name} names its kind, {kind}"
        );
        let line = screen.place_of(name).map(|(line, _)| line);
        assert!(
            line > line_above,
            "{name} comes after the generator before it"
        );
        line_above = line;
    }
    let new_row = screen.place_of(marks::MSG_NEW_ROW).map(|(line, _)| line);
    assert!(new_row > line_above, "the + row comes last");
}

/// A generator made from the page opens on its own page, and ESC from there comes back with the cursor on the new
/// generator's row, wherever its name sorts it.
#[test]
fn the_cursor_is_on_a_generator_made_here_after_coming_back() {
    let mut tracker = mixed_kinds_page();
    let (_, section, _) = listed_kinds()[0];
    let names_before = tracker.app.document.names_of(section);
    tracker.press(first_key(&Keys::ADD));
    tracker.press(first_key(&ChoiceKeys::CHOOSE));
    tracker.press(first_key(&Keys::BACK));
    let names_after = tracker.app.document.names_of(section);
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
