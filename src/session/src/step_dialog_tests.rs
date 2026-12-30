// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's step has after what a person does in its Chord window or its Keyswitch window: what was chosen
//! last, whatever closes the window, the chords gone through as one step of undo and each keyswitch as one of its own;
//! and a window closed on the chord it opened on leaves the set and its undo steps as they were.

use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords, Tension};
use llamatron_model::pages::chord_lists::ChordList;

use crate::input::key::Key;
use crate::open_dialog::DialogSpot::{ChordRow, FlyoutRow, Slot};
use crate::testing::constants::{MAJOR_SCALE, MINOR_SCALE, NOTE_HEARD, TUNE};
use crate::testing::reads::Read::{
    DialogOpen, FlyoutOpen, Heard, Keyswitches, Scenes, Step, UndoSteps, Unsaved,
};
use crate::testing::starts::CaseStart;
use crate::testing::Act::{self, AddScene, Click, Leave, Listen, Press, Redo};
use crate::testing::{run, Case};

const CHORD: &str = PatternRowWords::CHORD;
const TENSION: &str = PatternRowWords::TENSION;
const SCALE: &str = PatternRowWords::CHORD_SCALE;
const DOWN: Act = Press(Key::Down);
const UP: Act = Press(Key::Up);
const ESC: Act = Press(Key::Escape);
const ENTER: Act = Press(Key::Enter);
/// The scenes with the one added again that the start undid.
const WITH_SCENE_REDONE: &[&str] = &["scene-1", "scene-2", "scene-3", "scene-4"];
/// A click on the major chord of the Quality list, on the first tension, on the first row of scales to borrow, and on
/// the first keyswitch slot.
const MAJOR: Act = Click(ChordRow(ChordList::Quality, 1));
const FLAT_NINE: Act = Click(ChordRow(ChordList::Tension, 0));
const COMMON_SCALES: Act = Click(ChordRow(ChordList::Scale, 1));
const SLOT: Act = Click(Slot(0));

/// The Chord window, open on the Quality list of a step with no chord.
const CHORD_WINDOW: &[Case] = &[
    (&[DOWN], &[Step(CHORD, ChordSymbol::MAJOR), Heard(NOTE_HEARD)]),
    (&[Listen, DOWN], &[Step(CHORD, ChordSymbol::MAJOR), Heard(TUNE)]),
    (&[DOWN, ESC], &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(false), UndoSteps(1)]),
    (&[DOWN, Leave], &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(false), UndoSteps(1)]),
    (&[DOWN, ENTER], &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(false), UndoSteps(1)]),
    (&[DOWN, DOWN, Leave], &[Step(CHORD, ChordSymbol::MINOR), DialogOpen(false), UndoSteps(1)]),
    (
        &[DOWN, AddScene, DOWN, ESC],
        &[Step(CHORD, ChordSymbol::MINOR), DialogOpen(false), Scenes(WITH_SCENE_REDONE)],
    ),
    (&[ESC], &[Step(CHORD, ""), DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (&[Leave], &[Step(CHORD, ""), DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (&[Leave, Redo], &[Scenes(WITH_SCENE_REDONE)]),
    (&[DOWN, UP, Leave], &[Step(CHORD, ""), DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (&[DOWN, UP, Leave, Redo], &[Scenes(WITH_SCENE_REDONE)]),
    (
        &[DOWN, AddScene, UP, Leave],
        &[Step(CHORD, ""), DialogOpen(false), Scenes(WITH_SCENE_REDONE)],
    ),
    (&[MAJOR], &[Step(CHORD, ChordSymbol::MAJOR)]),
    (&[MAJOR, FLAT_NINE], &[Step(TENSION, Tension::FLAT_NINTH)]),
    (&[MAJOR, FLAT_NINE, Click(ChordRow(ChordList::Tension, 1))], &[Step(TENSION, "b9 9")]),
    (&[MAJOR, FLAT_NINE, FLAT_NINE], &[Step(TENSION, "")]),
    (&[COMMON_SCALES], &[FlyoutOpen(true), Step(SCALE, MINOR_SCALE)]),
    (&[COMMON_SCALES, ESC], &[FlyoutOpen(false), DialogOpen(true), Step(SCALE, "")]),
    (&[COMMON_SCALES, Click(FlyoutRow(1))], &[FlyoutOpen(false), Step(SCALE, MAJOR_SCALE)]),
];

/// The Keyswitch window, open on a step with no keyswitch.
const KEYSWITCH_WINDOW: &[Case] = &[
    (&[SLOT], &[Keyswitches(&[0]), DialogOpen(true), UndoSteps(1)]),
    (&[SLOT, ESC], &[Keyswitches(&[0]), DialogOpen(false), UndoSteps(1)]),
    (&[SLOT, Leave], &[Keyswitches(&[0]), DialogOpen(false), UndoSteps(1)]),
    (&[SLOT, SLOT, Leave], &[Keyswitches(&[]), DialogOpen(false), UndoSteps(2)]),
    (&[Leave], &[Keyswitches(&[]), DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (&[Leave, Redo], &[Scenes(WITH_SCENE_REDONE)]),
];

#[test]
fn a_step_has_the_chord_chosen_in_its_chord_dialog() {
    run(CaseStart::ChordDialog, CHORD_WINDOW);
}

#[test]
fn a_step_has_the_keyswitches_chosen_in_its_keyswitch_dialog() {
    run(CaseStart::KeyswitchDialog, KEYSWITCH_WINDOW);
}
