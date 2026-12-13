// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of how pages draw reports exactly the lines of a sample page that counts characters, aligns text with a
//! format, writes a box character or builds a setting's field itself, and of a sample widget only those that count
//! characters: each sample, `data/page_drawing_sample.rs` and `data/page_drawing_widget_sample.rs`, marks each such
//! line with the comment `flagged`.

use llamatron_checks::page_drawing::run;

use crate::marked_and_reported;

/// The samples, beside the tests.
const PAGE_SAMPLE: &str = "tests/data/page_drawing_sample.rs";
const WIDGET_SAMPLE: &str = "tests/data/page_drawing_widget_sample.rs";
/// The option that reads the files named as widgets.
const WIDGETS_FLAG: &str = "--widgets";

/// The check reports the page sample's marked lines and no other: a field's own constructor or a gauge's helper among
/// them, a field's heading and the shared field builder not.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let (marked, reported) = marked_and_reported(run, PAGE_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// A widget is held to measuring in cells alone: its padding and its boxes go unreported, a character count does not.
#[test]
fn a_widget_is_held_to_cell_widths_alone() {
    let (marked, reported) = marked_and_reported(run, WIDGET_SAMPLE, &[WIDGETS_FLAG]);
    assert_eq!(reported, marked);
}
