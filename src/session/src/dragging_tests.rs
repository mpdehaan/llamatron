// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where each thing a person drags lands, and what the set then has: as one step of undo, or nothing changed where it
//! cannot land.

use llamatron_model::pages::sidebar_modes::SidebarMode::{Grooves, Patterns, Scales};
use llamatron_strings::messages::MSG_PASTE_TRACK_AMONG_ITS_KIND;

use crate::input::key::Key;
use crate::testing::constants::{
    BASS, BEAT, CHORUS, DRUM_GROUP, GROOVE_REFUSED, KIT_REFUSED, LEAD, MAIN, MELODIC_REFUSED,
    MULTITAP, NEW_MAIN, SCALE_REFUSED, SECOND_MAIN, SOLO, TUNE,
};
use crate::testing::places::Place::{
    AddRow, AddScene, Cell, Effect, Group, Item, NewScene, NewSceneAndTrack, NewTrack, Row, Scene,
    Track, Ungrouped,
};
use crate::testing::reads::Read::{
    Clip, CursorOn, Effects, Groove, InGroup, LandsOn, Rows, Scale, Scenes, Status, Tracks,
    UndoSteps,
};
use crate::testing::starts::CaseStart;
use crate::testing::Act::{self, Drag, LetGo, Press};
use crate::testing::DropResult::{After, Before, NotDragged, Nowhere, Onto, Refused};
use crate::testing::{run, Case};

/// The key that picks up a row, and those that move it, drop it and put it back.
const PICK_UP: Act = Press(Key::Character('m'));
const DOWN: Act = Press(Key::Down);
const UP: Act = Press(Key::Up);
const DROP: Act = Press(Key::Enter);
const ESC: Act = Press(Key::Escape);

/// A scene, a track and a clip of Arrange. A scene or a track takes the place of the one it is let go on; a clip moves
/// to an empty cell of its kind.
const ARRANGE: &[Case] = &[
    (
        &[Drag(Scene(1), Cell(1, 3)), LetGo],
        &[LandsOn(Scene(3), After), Scenes(&["scene-2", "scene-3", "scene-1"]), UndoSteps(1)],
    ),
    (
        &[Drag(Scene(3), Scene(1)), LetGo],
        &[LandsOn(Scene(1), Before), Scenes(&["scene-3", "scene-1", "scene-2"])],
    ),
    (&[Drag(Scene(1), Scene(3)), ESC, LetGo], &[LandsOn(Scene(3), NotDragged)]),
    (
        &[Drag(Track(3), Cell(1, 2)), LetGo],
        &[LandsOn(Track(1), Before), Tracks(&[SECOND_MAIN, MAIN, DRUM_GROUP]), UndoSteps(1)],
    ),
    (
        &[Drag(Track(1), Track(2)), LetGo],
        &[LandsOn(Track(2), Refused), Status(MSG_PASTE_TRACK_AMONG_ITS_KIND)],
    ),
    (
        &[Drag(Cell(1, 1), Cell(3, 1)), LetGo],
        &[LandsOn(Cell(3, 1), Onto), Clip(3, 1, &[TUNE, BASS, LEAD]), Clip(1, 1, &[])],
    ),
    (&[Drag(Cell(1, 1), Cell(1, 3)), LetGo], &[Clip(1, 3, &[TUNE, BASS, LEAD])]),
    (
        &[Drag(Cell(1, 1), Cell(3, 3)), LetGo],
        &[Clip(3, 3, &[TUNE, BASS, LEAD]), CursorOn(Cell(3, 3)), UndoSteps(1)],
    ),
    (
        &[Drag(Cell(1, 1), Cell(2, 3)), LetGo],
        &[LandsOn(Cell(2, 3), Refused), Status(MELODIC_REFUSED)],
    ),
    (&[Drag(Cell(1, 1), Cell(1, 2)), LetGo], &[LandsOn(Cell(1, 2), Nowhere)]),
    (&[Drag(Cell(1, 1), Cell(1, 1)), LetGo], &[LandsOn(Cell(1, 1), Nowhere)]),
    (&[Drag(Cell(1, 1), Scene(3)), LetGo], &[LandsOn(Scene(3), Nowhere)]),
    (&[Drag(Cell(1, 1), Track(3)), LetGo], &[LandsOn(Track(3), Nowhere)]),
    (&[Drag(Cell(1, 1), NewTrack), LetGo], &[LandsOn(NewTrack, Nowhere)]),
    (&[Drag(Cell(1, 1), NewScene(1)), LetGo], &[LandsOn(NewScene(1), Nowhere)]),
    (&[Drag(Cell(3, 1), Cell(3, 2)), LetGo], &[LandsOn(Cell(3, 2), NotDragged)]),
];

/// An item of the sidebar let go on Arrange: a pattern plays there, and a groove or a scale is the setting of what it is
/// let go on.
const SIDEBAR_ITEMS: &[Case] = &[
    (
        &[Drag(Item(Patterns, SOLO), Cell(1, 1)), LetGo],
        &[LandsOn(Cell(1, 1), Onto), Clip(1, 1, &[SOLO]), UndoSteps(1)],
    ),
    (&[Drag(Item(Patterns, SOLO), Cell(1, 3)), LetGo], &[Clip(1, 3, &[SOLO])]),
    (
        &[Drag(Item(Patterns, BEAT), Cell(1, 3)), LetGo],
        &[LandsOn(Cell(1, 3), Refused), Status(KIT_REFUSED)],
    ),
    (
        &[Drag(Item(Patterns, SOLO), NewTrack), LetGo],
        &[Tracks(&[MAIN, SECOND_MAIN, NEW_MAIN, DRUM_GROUP]), Clip(4, 1, &[SOLO]), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Patterns, BEAT), NewTrack), LetGo],
        &[LandsOn(NewTrack, Refused), Status(KIT_REFUSED)],
    ),
    (
        &[Drag(Item(Patterns, SOLO), NewScene(1)), LetGo],
        &[LandsOn(NewScene(1), Onto), Clip(1, 4, &[SOLO]), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Patterns, BEAT), NewScene(1)), LetGo],
        &[LandsOn(NewScene(1), Refused), CursorOn(AddScene)],
    ),
    (&[Drag(Item(Patterns, SOLO), NewSceneAndTrack), LetGo], &[Clip(4, 4, &[SOLO]), UndoSteps(1)]),
    (
        &[Drag(Item(Grooves, "groove-1"), Scene(1)), LetGo],
        &[LandsOn(Scene(1), Onto), Groove(1, "groove-1"), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Grooves, "groove-1"), Cell(1, 1)), LetGo],
        &[LandsOn(Cell(1, 1), Refused), Status(GROOVE_REFUSED)],
    ),
    (
        &[Drag(Item(Scales, "scale-1"), Cell(1, 1)), LetGo],
        &[LandsOn(Cell(1, 1), Onto), Scale(1, 1, "scale-1"), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Scales, "scale-1"), Track(1)), LetGo],
        &[LandsOn(Track(1), Refused), Status(SCALE_REFUSED)],
    ),
];

/// A pattern let go on a group's heading or among its patterns joins the group; under those in none, it leaves its own.
const GROUPS: &[Case] = &[
    (
        &[Drag(Item(Patterns, SOLO), Group(DRUM_GROUP)), LetGo],
        &[LandsOn(Group(DRUM_GROUP), Onto), InGroup(SOLO, DRUM_GROUP), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Patterns, SOLO), Item(Patterns, BEAT)), LetGo],
        &[LandsOn(Group(DRUM_GROUP), Onto), InGroup(SOLO, DRUM_GROUP)],
    ),
    (
        &[Drag(Item(Patterns, BEAT), Ungrouped), LetGo],
        &[LandsOn(Ungrouped, Onto), InGroup(BEAT, "")],
    ),
    (
        &[Drag(Item(Patterns, BEAT), Item(Patterns, SOLO)), LetGo],
        &[LandsOn(Ungrouped, Onto), InGroup(BEAT, "")],
    ),
    (
        &[Drag(Item(Patterns, BEAT), Group(DRUM_GROUP)), LetGo],
        &[LandsOn(Group(DRUM_GROUP), Nowhere)],
    ),
    (&[Drag(Item(Patterns, SOLO), Item(Patterns, TUNE)), LetGo], &[LandsOn(Ungrouped, Nowhere)]),
];

/// A pattern let go on a clip's list goes in before the row it is let go on, or last; a row of the list takes the place
/// of the row it is let go on; and a row picked up by M moves along the list, stopping at either end, the clip playing
/// it there once ENTER drops it.
const CLIP_PATTERNS: &[Case] = &[
    (
        &[Drag(Item(Patterns, SOLO), Row(BASS)), LetGo],
        &[LandsOn(Row(BASS), Before), Rows(&[TUNE, SOLO, BASS, LEAD]), UndoSteps(1)],
    ),
    (
        &[Drag(Item(Patterns, SOLO), AddRow), LetGo],
        &[LandsOn(AddRow, Before), Rows(&[TUNE, BASS, LEAD, SOLO])],
    ),
    (
        &[Drag(Item(Patterns, BEAT), Row(BASS)), LetGo],
        &[LandsOn(Row(BASS), Refused), Status(KIT_REFUSED)],
    ),
    (
        &[Drag(Row(TUNE), Row(LEAD)), LetGo],
        &[LandsOn(Row(LEAD), After), Rows(&[BASS, LEAD, TUNE]), UndoSteps(1)],
    ),
    (&[Drag(Row(TUNE), AddRow), LetGo], &[Rows(&[BASS, LEAD, TUNE])]),
    (
        &[Drag(Row(LEAD), Row(TUNE)), LetGo],
        &[LandsOn(Row(TUNE), Before), Rows(&[LEAD, TUNE, BASS])],
    ),
    (&[PICK_UP, DOWN], &[Rows(&[BASS, TUNE, LEAD]), Clip(1, 1, &[TUNE, BASS, LEAD])]),
    (&[PICK_UP, DOWN, DOWN, DOWN, DROP], &[Clip(1, 1, &[BASS, LEAD, TUNE]), UndoSteps(1)]),
    (&[PICK_UP, DOWN, UP], &[Rows(&[TUNE, BASS, LEAD])]),
    (&[PICK_UP, DOWN, ESC], &[Rows(&[TUNE, BASS, LEAD]), UndoSteps(0)]),
];

/// An effect let go on another slot takes its place, the two swapping.
const EFFECTS: &[Case] = &[
    (
        &[Drag(Effect(1), Effect(3)), LetGo],
        &[LandsOn(Effect(3), Onto), Effects(&["", MULTITAP, CHORUS]), UndoSteps(1)],
    ),
    (&[Drag(Effect(1), Effect(2)), LetGo], &[Effects(&[MULTITAP, CHORUS]), CursorOn(Effect(2))]),
    (&[Drag(Effect(1), Effect(1)), LetGo], &[LandsOn(Effect(1), Nowhere)]),
    (&[Drag(Effect(3), Effect(1)), LetGo], &[LandsOn(Effect(1), NotDragged)]),
];

#[test]
fn a_thing_of_arrange_lands_where_it_is_let_go() {
    run(CaseStart::Arrange, ARRANGE);
}

#[test]
fn an_item_of_the_sidebar_plays_or_is_set_where_it_is_let_go() {
    run(CaseStart::Arrange, SIDEBAR_ITEMS);
}

#[test]
fn a_pattern_joins_the_group_it_is_let_go_in() {
    run(CaseStart::Arrange, GROUPS);
}

#[test]
fn a_clips_patterns_are_in_the_order_they_are_let_go_in() {
    run(CaseStart::ClipPatterns, CLIP_PATTERNS);
}

#[test]
fn an_effect_takes_the_place_of_the_slot_it_is_let_go_on() {
    run(CaseStart::Instrument, EFFECTS);
}
