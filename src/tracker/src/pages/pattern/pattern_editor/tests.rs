// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `pattern_editor`.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{keys, label_keys};

use super::*;
use crate::document::Document;
use crate::pages::pattern::open_clip_pattern;
use crate::testing::screen_reader::Screen;
use crate::ui::app::Tracker;

/// A pattern written for a scale of five notes, played under one of seven, says so in its header.
#[test]
fn a_pattern_under_a_scale_of_another_size_says_what_it_was_written_for() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/pentatonic_pattern_under_major.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker
        .app
        .show_page(open_clip_pattern(spec::TUNE, Vec::new(), label_keys::LEAD));
    tracker.settle();
    let scale_length = 5;
    let written_for = named(
        labels::MSG_WRITTEN_FOR,
        &[
            (fill::SCALE, "".into()),
            (fill::LENGTH, scale_length.into()),
        ],
    );
    let screen = Screen::of(&tracker);
    let written = written_for
        .trim_start_matches(messages::MSG_LIST_JOIN)
        .trim();
    assert!(screen.shows(written), "{:#?}", screen.lines());
}

/// The pattern editor reports where its grid draws the cursor, and Right moves the reported cell along its line to
/// the step after.
#[test]
fn the_grid_reports_its_cursor_and_right_moves_it_along_the_line() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/one_clip_set.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker
        .app
        .show_page(open_clip_pattern(spec::TUNE, Vec::new(), label_keys::LEAD));
    tracker.settle();
    let before = Screen::of(&tracker)
        .cursor_area()
        .expect("the cursor is reported");
    tracker.press(keys::RIGHT);
    let after = Screen::of(&tracker)
        .cursor_area()
        .expect("the cursor is reported");
    assert_eq!(after.top, before.top);
    assert!(after.left > before.left, "{before:?} then {after:?}");
}
