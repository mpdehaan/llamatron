// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an instrument's keyswitch map has after what a person does in the Keyswitch Map: the names typed and the notes
//! picked, as one step of undo once answered OK, and what it had once left by Cancel or ESC.

use llamatron_model::commands::action::DialogAnswer;

use crate::input::key::Key;
use crate::keyswitch_map::MapColumn::{Name, Note};
use crate::keyswitch_map::MapPlace::{Button, Cell};
use crate::open_dialog::AnswerButton;
use crate::open_dialog::DialogSpot::{MapCell, NoteKey, OpenMapCell};
use crate::testing::constants::{C_SHARP_NOTE, G_NOTE, LEGATO, MUTE};
use crate::testing::reads::Read::{DialogOpen, MapCursor, PickedNote, Slot, TypedName, UndoSteps};
use crate::testing::starts::CaseStart;
use crate::testing::Act::{self, Answer, Click, Press, Type};
use crate::testing::{run, Case};

const RENAME: Act = Press(Key::Character('n'));
const NAME: Act = Type(LEGATO);
const ENTER: Act = Press(Key::Enter);
const RIGHT: Act = Press(Key::Right);
const ESC: Act = Press(Key::Escape);
const OK: Act = Answer(DialogAnswer::Yes);
const CANCEL: Act = Answer(DialogAnswer::No);

/// The map open on a map of empty slots, the cursor on the first slot's name.
const CASES: &[Case] = &[
    (&[RENAME, NAME, ENTER, OK], &[Slot(0, LEGATO), DialogOpen(false), UndoSteps(1)]),
    (&[RENAME, NAME, ESC], &[TypedName(""), DialogOpen(true)]),
    (
        &[RENAME, NAME, ENTER, Press(Key::Backspace), OK],
        &[Slot(0, ""), DialogOpen(false), UndoSteps(0)],
    ),
    (&[RENAME, NAME, ENTER, CANCEL], &[Slot(0, ""), DialogOpen(false), UndoSteps(0)]),
    (&[RENAME, NAME, ENTER, ESC], &[Slot(0, ""), DialogOpen(false)]),
    (&[ENTER], &[PickedNote(Some(0))]),
    (&[ENTER, RIGHT], &[PickedNote(Some(1))]),
    (&[ENTER, RIGHT, Press(Key::Up)], &[PickedNote(Some(13))]),
    (&[ENTER, RIGHT, ENTER, OK], &[Slot(0, C_SHARP_NOTE), UndoSteps(1)]),
    (&[ENTER, RIGHT, ESC], &[PickedNote(None), DialogOpen(true)]),
    (&[ENTER, RIGHT, ESC, OK], &[Slot(0, ""), DialogOpen(false)]),
    (&[ENTER, Click(NoteKey(7))], &[PickedNote(None)]),
    (&[ENTER, Click(NoteKey(7)), OK], &[Slot(0, G_NOTE)]),
    (&[Click(MapCell(3, Note))], &[MapCursor(Cell(3, Note)), PickedNote(None)]),
    (
        &[Click(MapCell(2, Note)), Click(OpenMapCell(2, Note))],
        &[MapCursor(Cell(2, Note)), PickedNote(Some(0))],
    ),
    (
        &[Click(MapCell(2, Name)), Click(OpenMapCell(2, Name)), Type(MUTE)],
        &[MapCursor(Cell(2, Name)), TypedName(MUTE)],
    ),
    (&[Click(MapCell(9, Name)), Press(Key::Down)], &[MapCursor(Button(AnswerButton::Yes))]),
];

#[test]
fn an_instruments_slots_have_the_names_and_notes_given_in_its_keyswitch_map() {
    run(CaseStart::KeyswitchMap, CASES);
}
