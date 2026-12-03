// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the main screen.

use llamatron_names::keys;

use super::*;
use crate::document::Document;
use crate::main::tracker::Tracker;
use crate::page_core::app::{LARGE_HEIGHT, LARGE_WIDTH, SMALL_HEIGHT, SMALL_WIDTH};
use crate::testing::screen_reader::{go_to_cell, Screen};

fn boxed_width(tracker: &Tracker, page: &str) -> usize {
    let screen = Screen::of(tracker);
    assert!(screen.boxes_line_of(page), "{page}");
    let boxed = screen.boxed().expect("a boxed button");
    boxed.right - boxed.left
}

#[test]
fn a_page_below_arrange_has_one_button_of_a_row() {
    let mut tracker = Tracker::new(Document::new_set().expect("a new set"));
    let arrange = boxed_width(&tracker, labels::PageName::ARRANGE);
    let scales_page = labels::PageName::SCALES;
    go_to_cell(&mut tracker, scales_page, scales_page);
    let scales = boxed_width(&tracker, scales_page);
    tracker.press(keys::DOWN);
    assert_eq!(boxed_width(&tracker, labels::PageName::GROOVES), scales);
    assert!(arrange > scales * 2);
}

#[test]
fn down_passes_over_a_row_with_no_button_below() {
    let mut tracker = Tracker::new(Document::new_set().expect("a new set"));
    let generators = labels::PageName::GENERATORS;
    go_to_cell(&mut tracker, generators, generators);
    tracker.press(keys::DOWN);
    assert!(Screen::of(&tracker).boxes_line_of(labels::PageName::IMPORT));
    tracker.press(keys::UP);
    assert!(Screen::of(&tracker).boxes_line_of(generators));
}

#[test]
fn the_main_screen_names_each_page_once() {
    let mut tracker = Tracker::new(Document::new_set().expect("a new set"));
    let pages = [
        labels::PageName::ARRANGE,
        labels::PageName::SONGS,
        labels::PageName::PATTERNS,
        labels::PageName::SCALES,
        labels::PageName::GENERATORS,
        labels::PageName::DRAWS,
        labels::PageName::GROOVES,
    ];
    for (width, height) in [(SMALL_WIDTH, SMALL_HEIGHT), (LARGE_WIDTH, LARGE_HEIGHT)] {
        tracker.resize(width, height);
        let screen = Screen::of(&tracker);
        for page in pages {
            let cell = format!(" {page} ");
            let count = screen
                .lines()
                .iter()
                .map(|line| line.matches(&cell).count())
                .sum::<usize>();
            assert_eq!(
                count,
                1,
                "{page} at {width}x{height}:\n{:#?}",
                screen.lines()
            );
        }
    }
}
