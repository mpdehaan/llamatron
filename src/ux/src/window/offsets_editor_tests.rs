// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Offsets of an Arp as a person uses them: turning them on, and dragging a step's bar.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_drawing::step_drawing::GAUGE_LEVELS;
use llamatron_model::objects::generators::arp::{MSG_OFFSET_STEPS_LABEL, OFFSETS};
use llamatron_model::objects::generators::constants::generators;
use llamatron_session::input::key::Key;

use crate::testing::constants::UNDO_KEY;
use crate::testing::live_pages::{reader_on_generator, test_clip_generator};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiGridCell;

/// The line where the bars start, under the steps' numbers and the levels above 0.
const ZERO_LINE: i64 = 1 + GAUGE_LEVELS;
/// A column of the first step's cell.
const FIRST_STEP_COLUMN: u32 = 1;
/// How many steps the Offsets have when they are first turned on.
const NEW_STEPS: usize = 8;

/// A reader on the first step of the Offsets of a clip's Arp, turned on for the first time.
pub(super) fn on_offsets() -> UiDescriptionReader {
    let mut reader = reader_on_generator(generators::ARP);
    reader.move_to(MSG_OFFSET_STEPS_LABEL);
    reader.press(Key::Home);
    reader
}

fn offsets(reader: &UiDescriptionReader) -> Option<Vec<Option<i64>>> {
    let arp = test_clip_generator(&reader.window().session.document, generators::ARP);
    arp.settings(reader.window().session.document.scope())?.own(&OFFSETS)
}

/// The character of the bar at a level, on the first step.
fn at_level(level: i64) -> UiGridCell {
    let line = u32::try_from(ZERO_LINE - level).expect("a line of the drawing");
    UiGridCell::new(line, FIRST_STEP_COLUMN)
}

/// The offsets with the first step at a level and the rest at 0.
fn first_at(level: i64) -> Option<Vec<Option<i64>>> {
    let mut steps = vec![Some(0); NEW_STEPS];
    steps[0] = Some(level);
    Some(steps)
}

#[test]
fn a_drag_sets_a_new_offset_where_the_pointer_is_as_one_undo_step() {
    let mut reader = on_offsets();
    let before = offsets(&reader);
    let (start, up, down) = (1, 4, -2);
    reader.drag_in_drawing(at_level(start), &[at_level(up), at_level(down)]);
    assert_eq!(offsets(&reader), first_at(down));
    reader.press(UNDO_KEY);
    assert_eq!(offsets(&reader), before, "the drag is one undo step");
    let past_the_top = at_level(GAUGE_LEVELS + 1);
    reader.drag_in_drawing(at_level(start), &[past_the_top]);
    assert_eq!(offsets(&reader), first_at(GAUGE_LEVELS), "a drag past the top stops at the top");
}
