// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's step has after what a person does in its Chord dialog or its Keyswitch dialog: the choice as one
//! step of undo once answered OK, and what it had once left by ESC.

use llamatron_model::commands::action::DialogAnswer;
use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords, Tension};
use llamatron_model::pages::chord_lists::ChordList;

use crate::input::key::Key;
use crate::open_dialog::DialogSpot::{ChordRow, FlyoutRow, Slot};
use crate::testing::constants::{MAJOR_SCALE, MINOR_SCALE, NINTHS, NOTE_HEARD, TUNE};
use crate::testing::reads::Read::{DialogOpen, FlyoutOpen, Heard, Keyswitches, Step, UndoSteps};
use crate::testing::starts::CaseStart;
use crate::testing::Act::{self, Answer, Click, Listen, Press};
use crate::testing::{run, Case};

const CHORD: &str = PatternRowWords::CHORD;
const TENSION: &str = PatternRowWords::TENSION;
const SCALE: &str = PatternRowWords::CHORD_SCALE;
const DOWN: Act = Press(Key::Down);
const ESC: Act = Press(Key::Escape);
const OK: Act = Answer(DialogAnswer::Yes);
/// A click on the major chord of the Quality list, on the first tension, on the first row of scales to borrow, and on
/// the first keyswitch slot.
const MAJOR: Act = Click(ChordRow(ChordList::Quality, 1));
const FLAT_NINE: Act = Click(ChordRow(ChordList::Tension, 0));
const COMMON_SCALES: Act = Click(ChordRow(ChordList::Scale, 1));
const SLOT: Act = Click(Slot(0));

/// The Chord dialog, open on the Quality list of a step with no chord.
const CHORD_DIALOG: &[Case] = &[
    (&[DOWN], &[Step(CHORD, ChordSymbol::MAJOR), Heard(NOTE_HEARD)]),
    (&[Listen, DOWN], &[Step(CHORD, ChordSymbol::MAJOR), Heard(TUNE)]),
    (&[DOWN, ESC], &[Step(CHORD, ""), DialogOpen(false)]),
    (&[DOWN, DOWN, OK], &[Step(CHORD, ChordSymbol::MINOR), DialogOpen(false), UndoSteps(1)]),
    (&[DOWN, Press(Key::Enter)], &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(false)]),
    (&[MAJOR], &[Step(CHORD, ChordSymbol::MAJOR)]),
    (&[MAJOR, FLAT_NINE], &[Step(TENSION, Tension::FLAT_NINTH)]),
    (&[MAJOR, FLAT_NINE, Click(ChordRow(ChordList::Tension, 1))], &[Step(TENSION, NINTHS)]),
    (&[MAJOR, FLAT_NINE, FLAT_NINE], &[Step(TENSION, "")]),
    (&[COMMON_SCALES], &[FlyoutOpen(true), Step(SCALE, MINOR_SCALE)]),
    (&[COMMON_SCALES, ESC], &[FlyoutOpen(false), DialogOpen(true), Step(SCALE, "")]),
    (&[COMMON_SCALES, Click(FlyoutRow(1))], &[FlyoutOpen(false), Step(SCALE, MAJOR_SCALE)]),
];

/// The Keyswitch dialog, open on a step with no keyswitch.
const KEYSWITCH_DIALOG: &[Case] = &[
    (&[SLOT, OK], &[Keyswitches(&[0]), DialogOpen(false), UndoSteps(1)]),
    (&[SLOT, ESC], &[Keyswitches(&[]), DialogOpen(false)]),
    (&[SLOT, SLOT, OK], &[Keyswitches(&[]), DialogOpen(false)]),
];

#[test]
fn a_step_has_the_chord_chosen_in_its_chord_dialog() {
    run(CaseStart::ChordDialog, CHORD_DIALOG);
}

#[test]
fn a_step_has_the_keyswitches_chosen_in_its_keyswitch_dialog() {
    run(CaseStart::KeyswitchDialog, KEYSWITCH_DIALOG);
}
