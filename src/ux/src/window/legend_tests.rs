// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A click on an entry of a page's legend gives its command as its keys do, the cursor left where it is (2474): one
//! that acts on the cursor's step, Insert step, and one on the whole pattern, Manipulate.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_math::Rational;
use llamatron_strings::labels::MSG_STEPS_SHORT_LABEL;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{melodic_pattern, on_pattern};
use crate::testing::constants::{INSERT_STEP_KEY, MANIPULATE_KEY};
use crate::testing::UiDescriptionReader;

/// The page of a melodic pattern, the cursor on a later step of its Roll.
fn on_a_step() -> UiDescriptionReader {
    on_pattern(&melodic_pattern(&wizard_song()))
}

/// The pattern's count of steps.
pub(super) fn step_count(reader: &UiDescriptionReader) -> i64 {
    Rational::parse_whole(reader.value(MSG_STEPS_SHORT_LABEL)).expect("a count of steps")
}

#[test]
fn a_click_on_insert_step_in_the_legend_puts_a_step_in_where_the_key_does_leaving_the_cursor() {
    let (mut pressed, mut clicked) = (on_a_step(), on_a_step());
    let (cursor, steps) = (clicked.pattern_grid().cursor(), step_count(&clicked));
    pressed.press(INSERT_STEP_KEY);
    clicked.click_legend(ActionTitle::INSERT_STEP);
    assert_eq!(step_count(&clicked), steps + 1);
    assert_eq!(clicked.saved_set(), pressed.saved_set());
    let after = clicked.pattern_grid().cursor();
    assert_eq!(after, cursor, "a click on the legend leaves the cursor");
}

#[test]
fn a_click_on_manipulate_in_the_legend_opens_its_window_as_the_key_does_leaving_the_cursor() {
    let (mut pressed, mut clicked) = (on_a_step(), on_a_step());
    pressed.press(MANIPULATE_KEY);
    clicked.click_legend(ActionTitle::MANIPULATE);
    assert!(clicked.is_subwindow_open(), "Manipulate opens its window");
    assert_eq!(clicked.subwindow(), pressed.subwindow(), "the same window");
    assert_eq!(clicked.cursor(), pressed.cursor(), "a click on the legend leaves the cursor");
}
