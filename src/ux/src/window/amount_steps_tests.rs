// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `[` and `]` on the amount of a step in every drawing that has amounts, as a person undoes them: each time a step's
//! amount was changed is one undo step.

use llamatron_session::input::key::Key;

use crate::testing::constants::{INSERT_STEP_KEY, UNDO_KEY};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::arpeggio_editor_tests::on_arpeggio;
use crate::window::chords_editor_tests::on_progression;
use crate::window::draw_slots_tests::in_slots;
use crate::window::groove_editor_tests::on_new_groove;
use crate::window::kit_keys_tests::on_kit;
use crate::window::offsets_editor_tests::on_offsets;
use crate::window::pattern_keys_tests::on_grid;

/// The drawings with amounts, each by what a person calls it, with a reader whose cursor is on the first of two steps.
const DRAWINGS: &[(&str, UiReaderOpening)] = &[
    ("a groove's amounts", on_new_groove),
    ("an Arp's offsets", || with_a_second_step(on_offsets())),
    ("the arpeggio", || with_a_second_step(on_arpeggio())),
    ("a draw's slots", in_slots),
    ("a pattern's Degree", || UiDescriptionReader::of(on_grid().0)),
    ("a progression's Degree", || with_a_second_step(on_progression())),
    ("a kit's hits", on_two_hits),
    ("a kit's Velocity lane", || after_keys(on_two_hits(), &[Key::PageDown])),
];
/// The key that steps an amount up, and how many presses of it a run of them is.
const STEP_UP: Key = Key::Character(']');
const PRESSES: usize = 5;

/// An editor with a step put in before the only one it has.
fn with_a_second_step(reader: UiDescriptionReader) -> UiDescriptionReader {
    after_keys(reader, &[INSERT_STEP_KEY])
}

/// A kit's grid with a hit of one voice on each of its first two steps.
fn on_two_hits() -> UiDescriptionReader {
    let reader = UiDescriptionReader::of(on_kit());
    after_keys(reader, &[Key::Space, Key::Right, Key::Space, Key::Left])
}

/// A page after some keys pressed on it.
fn after_keys(mut reader: UiDescriptionReader, keys: &[Key]) -> UiDescriptionReader {
    press_all(&mut reader, keys);
    reader
}

/// The text of the page's drawings.
fn drawn_text(reader: &UiDescriptionReader) -> Vec<String> {
    reader.drawings().iter().flat_map(|drawing| drawing.lines.clone()).collect()
}

fn press_all(reader: &mut UiDescriptionReader, keys: &[Key]) {
    for key in keys {
        reader.press(*key);
    }
}

/// Every press of `]` on a step's amount until the cursor leaves the step is part of one undo step, whether the cursor
/// has left it or not when Ctrl+Z is pressed; coming back to the step begins another, and so does another step.
#[test]
fn ctrl_z_takes_back_each_time_a_steps_amount_was_changed_as_one_step() {
    // What a person does, in rows of one undo step each, the cursor back on the first step after each row.
    let cases: &[(&str, &[&[Key]])] = &[
        ("five presses", &[&[STEP_UP; PRESSES]]),
        ("presses, then another step", &[&[STEP_UP, STEP_UP, Key::Right, Key::Left]]),
        ("a press, away and back, a press", &[&[STEP_UP, Key::Right, Key::Left], &[STEP_UP]]),
        ("a press on each of two steps", &[&[STEP_UP], &[Key::Right, STEP_UP, Key::Left]]),
    ];
    for (drawing, open) in DRAWINGS {
        for (case, steps) in cases {
            let mut reader = open();
            reader.read();
            let mut shown = vec![drawn_text(&reader)];
            for keys in *steps {
                press_all(&mut reader, keys);
                let after = drawn_text(&reader);
                assert_ne!(Some(&after), shown.last(), "{drawing}, {case}: `]` changes it");
                shown.push(after);
            }
            for before in shown.iter().rev().skip(1) {
                reader.press(UNDO_KEY);
                assert_eq!(&drawn_text(&reader), before, "{drawing}, {case}: one Ctrl+Z a step");
            }
        }
    }
}
