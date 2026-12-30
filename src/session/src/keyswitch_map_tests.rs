// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an instrument's keyswitch map has after what a person does in the Keyswitch Map: each name typed and each note
//! picked, as a step of undo of its own, whatever then closes the window.

use crate::input::key::Key;
use crate::keyswitch_map::MapColumn::{self, Name, Note};
use crate::keyswitch_map::MapPlace;
use crate::open_dialog::DialogSpot::{MapCell, NoteKey, OpenMapCell};
use crate::testing::constants::{G_NOTE, LEGATO, MUTE};
use crate::testing::reads::Read::{DialogOpen, MapCursor, PickedNote, Slot, TypedName, UndoSteps};
use crate::testing::starts::CaseStart;
use crate::testing::Act::{self, Click, Leave, Press, Type};
use crate::testing::{run, Case};

const RENAME: Act = Press(Key::Character('n'));
const NAME: Act = Type(LEGATO);
const ENTER: Act = Press(Key::Enter);
const RIGHT: Act = Press(Key::Right);
const ESC: Act = Press(Key::Escape);

/// A cell of the map, by its slot and its column.
const fn cell(slot: usize, column: MapColumn) -> MapPlace {
    MapPlace { slot, column }
}

/// The map open on a map of empty slots, the cursor on the first slot's name.
const CASES: &[Case] = &[
    (&[RENAME, NAME, ENTER], &[Slot(0, LEGATO), DialogOpen(true), UndoSteps(1)]),
    (&[RENAME, NAME, ESC], &[Slot(0, LEGATO), TypedName(""), DialogOpen(true)]),
    (&[RENAME, NAME, Leave], &[Slot(0, LEGATO), DialogOpen(false), UndoSteps(1)]),
    (&[RENAME, NAME, ENTER, Press(Key::Backspace)], &[Slot(0, ""), UndoSteps(2)]),
    (&[RENAME, NAME, ENTER, ESC], &[Slot(0, LEGATO), DialogOpen(false), UndoSteps(1)]),
    (&[ENTER], &[PickedNote(Some(0))]),
    (&[ENTER, RIGHT], &[PickedNote(Some(1))]),
    (&[ENTER, RIGHT, Press(Key::Up)], &[PickedNote(Some(13))]),
    (&[ENTER, RIGHT, ENTER], &[Slot(0, "C#-2 (1)"), PickedNote(None), UndoSteps(1)]),
    (&[ENTER, RIGHT, ESC], &[Slot(0, ""), PickedNote(None), DialogOpen(true)]),
    (&[ENTER, Click(NoteKey(7))], &[Slot(0, G_NOTE), PickedNote(None)]),
    (&[Click(MapCell(cell(3, Note)))], &[MapCursor(cell(3, Note)), PickedNote(None)]),
    (
        &[Click(MapCell(cell(2, Note))), Click(OpenMapCell(cell(2, Note)))],
        &[MapCursor(cell(2, Note)), PickedNote(Some(0))],
    ),
    (
        &[Click(MapCell(cell(2, Name))), Click(OpenMapCell(cell(2, Name))), Type(MUTE)],
        &[MapCursor(cell(2, Name)), TypedName(MUTE)],
    ),
    (
        &[Click(MapCell(cell(9, Name))), Press(Key::Down), Press(Key::Up)],
        &[MapCursor(cell(8, Name))],
    ),
];

#[test]
fn an_instruments_slots_have_the_names_and_notes_given_in_its_keyswitch_map() {
    run(CaseStart::KeyswitchMap, CASES);
}
