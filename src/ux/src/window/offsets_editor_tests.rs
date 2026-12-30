// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Arp's offsets editor as a person uses it: ENTER on Offsets opens it with no steps, and a drag up and down a step's
//! gauge sets the step where the pointer is, as one undo step.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_drawing::row_grid::LABEL_WIDTH;
use llamatron_drawing::step_row::GAUGE_LEVELS;
use llamatron_model::objects::generators::arp::{MSG_OFFSETS_LABEL, OFFSETS};
use llamatron_model::objects::generators::constants::generators;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;

use crate::testing::constants::{INSERT_STEP_KEY, UNDO_KEY};
use crate::testing::live_pages::{reader_on_generator, test_clip_generator};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiGridCell;

/// The line of the editor's drawing the gauge's zero line stands on, under the remark, a blank line, the top rule,
/// the steps' numbers, the rule between and the levels above zero.
const ZERO_LINE: i64 = 5 + GAUGE_LEVELS;
/// A column of the first step's cell: past the bar, the row's label and the bar after it, two characters in.
const FIRST_STEP_COLUMN: u32 = LABEL_WIDTH as u32 + 4;

/// A reader on the editor of a clip's Arp's offsets, opened by ENTER on the field, with one step put in.
pub(super) fn on_offsets() -> UiDescriptionReader {
    let mut reader = reader_on_generator(generators::ARP);
    assert!(reader.move_to(MSG_OFFSETS_LABEL), "the cursor reaches Offsets");
    reader.press(Key::Enter);
    assert!(
        matches!(reader.window().page_address(), PageAddress::OwnEditor(_)),
        "ENTER opens the editor"
    );
    assert_eq!(offsets(&reader), None, "the Arp has no offsets yet");
    reader.press(INSERT_STEP_KEY);
    reader
}

/// The offsets the Arp has, none where it has none.
fn offsets(reader: &UiDescriptionReader) -> Option<Vec<Option<i64>>> {
    let arp = test_clip_generator(&reader.window().session.document, generators::ARP);
    arp.settings(reader.window().session.document.scope())?.own(&OFFSETS)
}

/// The character of the gauge at a level, on the first step.
fn at_level(level: i64) -> UiGridCell {
    let line = u32::try_from(ZERO_LINE - level).expect("a line of the drawing");
    UiGridCell::new(line, FIRST_STEP_COLUMN)
}

#[test]
fn a_drag_up_and_down_sets_the_step_where_the_pointer_stands_as_one_undo_step() {
    let mut reader = on_offsets();
    let (start, up, down) = (1, 4, -2);
    assert!(reader.drag_in_drawing(at_level(start), &[at_level(up), at_level(down)]));
    assert_eq!(offsets(&reader), Some(vec![Some(down)]));
    reader.press(UNDO_KEY);
    assert_eq!(offsets(&reader), Some(vec![Some(0)]), "the drag is one undo step");
    let past_the_top = at_level(GAUGE_LEVELS + up);
    assert!(reader.drag_in_drawing(at_level(start), &[past_the_top]));
    assert_eq!(offsets(&reader), Some(vec![Some(GAUGE_LEVELS)]), "past the top holds at the top");
}
