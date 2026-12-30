// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `[` and `]` on the amount of a step in every drawing that has amounts, and on the length of a note of the piano roll,
//! as a person undoes them: each time an amount or a length was changed is one undo step.

use llamatron_core::data::Data;
use llamatron_drawing::drawn::Drawing;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;

use crate::testing::constants::{INSERT_STEP_KEY, UNDO_KEY};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::arpeggio_editor_tests::on_arpeggio;
use crate::window::draw_slots_tests::in_slots;
use crate::window::groove_editor_tests::on_new_groove;
use crate::window::kit_keys_tests::on_kit;
use crate::window::offsets_editor_tests::on_offsets;
use crate::window::roll_keys_tests::on_roll_of;

/// The drawings with amounts, each by what a person calls it, with a reader whose cursor is on the first of two steps.
const DRAWINGS: &[(&str, UiReaderOpening)] = &[
    ("a groove's amounts", on_new_groove),
    ("an Arp's offsets", || with_a_second_step(on_offsets())),
    ("the arpeggio", || with_a_second_step(on_arpeggio())),
    ("a draw's slots", in_slots),
    ("a pattern's Velocity", on_two_velocities),
    ("a kit's hits", on_two_hits),
    ("a kit's Velocity lane", || after_keys(on_two_hits(), &[Key::PageDown])),
];
/// The keys that step an amount up and down, and how many presses of one a run of them is.
const STEP_UP: Key = Key::Character(']');
const STEP_DOWN: Key = Key::Character('[');
const PRESSES: usize = 5;
/// The key that makes a note of the piano roll sharp or flat.
const SHARP_OR_FLAT_KEY: Key = Key::Character('.');
/// The degree of the notes on the piano roll.
const DEGREE: i64 = 1;

/// An editor with a step put in before the only one it has.
fn with_a_second_step(reader: UiDescriptionReader) -> UiDescriptionReader {
    after_keys(reader, &[INSERT_STEP_KEY])
}

/// A kit's grid with a hit of one voice on each of its first two steps.
fn on_two_hits() -> UiDescriptionReader {
    let reader = UiDescriptionReader::of(on_kit());
    after_keys(reader, &[Key::Space, Key::Right, Key::Space, Key::Left])
}

/// A piano roll with the cursor on a note one step long, which another note on its row leaves room for the presses.
fn on_two_notes() -> UiDescriptionReader {
    let note = |step| (step, PatternRowWords::DEGREE, Data::whole(DEGREE));
    UiDescriptionReader::of(on_roll_of(&[note(0), note(PRESSES + 1)]))
}

/// The box Velocity open under a piano roll with a note on each of its first two steps, the cursor on the first's
/// Velocity.
fn on_two_velocities() -> UiDescriptionReader {
    let note = |step| (step, PatternRowWords::DEGREE, Data::whole(DEGREE));
    let mut window = on_roll_of(&[note(0), note(1)]);
    let visit = window.session.navigation.trail_mut().top_mut();
    visit.cursor = Some(Focus::BoxButton(RowSection::Velocity));
    after_keys(UiDescriptionReader::of(window), &[Key::Space, Key::Up, Key::Up, Key::Up])
}

/// A page after some keys pressed on it.
fn after_keys(mut reader: UiDescriptionReader, keys: &[Key]) -> UiDescriptionReader {
    press_all(&mut reader, keys);
    reader
}

/// The page's drawing as a person sees it now.
fn drawn(reader: &UiDescriptionReader) -> Option<Drawing> {
    reader.drawing().cloned()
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
            assert_undone_step_by_step(&format!("{drawing}, {case}"), open(), steps);
        }
    }
}

/// Every press of `[` and `]` on a note of the piano roll until the cursor leaves the note or another edit is made is
/// part of one undo step.
#[test]
fn ctrl_z_takes_back_each_time_a_notes_length_was_changed_as_one_step() {
    // What a person does, in rows of one undo step each, the cursor back on the note's first step after each row.
    let cases: &[(&str, &[&[Key]])] = &[
        ("five presses", &[&[STEP_UP; PRESSES]]),
        ("longer and shorter", &[&[STEP_UP, STEP_UP, STEP_DOWN]]),
        ("along the note", &[&[STEP_UP, STEP_UP, Key::Right, STEP_UP, Key::Left, STEP_UP]]),
        ("a press, off the note and back, a press", &[&[STEP_UP, Key::Up, Key::Down], &[STEP_UP]]),
        ("a press, another edit, a press", &[&[STEP_UP], &[SHARP_OR_FLAT_KEY], &[STEP_UP]]),
    ];
    for (case, steps) in cases {
        assert_undone_step_by_step(case, on_two_notes(), steps);
    }
}

/// Checks that each row of keys changes the page's drawing, and that each Ctrl+Z then takes one row back.
fn assert_undone_step_by_step(case: &str, mut reader: UiDescriptionReader, steps: &[&[Key]]) {
    reader.read();
    let mut shown = vec![drawn(&reader)];
    for keys in steps {
        press_all(&mut reader, keys);
        let after = drawn(&reader);
        assert_ne!(Some(&after), shown.last(), "{case}: the keys change it");
        shown.push(after);
    }
    for before in shown.iter().rev().skip(1) {
        reader.press(UNDO_KEY);
        assert_eq!(&drawn(&reader), before, "{case}: one Ctrl+Z a step");
    }
}
