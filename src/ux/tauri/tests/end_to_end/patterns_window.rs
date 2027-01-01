// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns on the tour, at the pictures' size and at the least: a pattern of each kind opened
//! from it, and the window in its place, whole and of one size whatever it is made to show.

use llamatron_strings::text::window::{MSG_PATTERNS_BY_GROUP, MSG_PATTERNS_BY_TRACK};
use llamatron_ux::testing::constants::TEST_TRACK;
use serde_json::Value;

use crate::constants::{
    DOWN, ESCAPE, KIT_PATTERN, LEAST_SIZE, MELODIC_PATTERN, PART_OF_PATTERN_NAMES, PATTERNS_KEY,
    RIGHT, TUNE_TRACK,
};
use crate::details::double_click_cell;
use crate::pattern_in_use::open_pattern;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// A text that no pattern's name has.
const NOT_FOUND: &str = "no pattern";

/// Something a person does in the window that changes what it shows, and what it then shows.
type UiWindowChange = (&'static str, fn(&mut UiTour));

const CHANGES: [UiWindowChange; 5] = [
    ("the tracks", |tour| tour.click(MSG_PATTERNS_BY_TRACK)),
    ("the patterns of a track", |tour| tour.click(TEST_TRACK)),
    ("the second pattern of a track", |tour| tour.press(&[RIGHT, DOWN])),
    ("the patterns searched for", |tour| search(tour, PART_OF_PATTERN_NAMES)),
    ("no pattern", |tour| search(tour, NOT_FOUND)),
];

fn search(tour: &mut UiTour, text: &str) {
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: text.to_string() });
}

pub(crate) fn the_window_of_the_patterns_is_used_at_both_sizes(tour: &mut UiTour) {
    double_click_cell(tour, TUNE_TRACK);
    size_of_window(tour, "the patterns for a clip");
    tour.name_look("the window that chooses a clip's pattern");
    tour.press(&[ESCAPE]);
    for pattern in [MELODIC_PATTERN, KIT_PATTERN] {
        open_pattern(tour, pattern);
        tour.walk_page(&format!("Patterns {pattern}"));
    }
    the_window_stays_one_size_whatever_it_shows(tour, "");
    tour.at_least_size(|tour| the_window_stays_one_size_whatever_it_shows(tour, LEAST_SIZE));
}

fn the_window_stays_one_size_whatever_it_shows(tour: &mut UiTour, size: &str) {
    tour.press(&[PATTERNS_KEY]);
    tour.click(MSG_PATTERNS_BY_GROUP);
    tour.press(&[DOWN, RIGHT]);
    let opened = size_of_window(tour, "the groups");
    tour.name_look(&format!("the window of the patterns{size}"));
    for (shown, change) in CHANGES {
        change(tour);
        let now = size_of_window(tour, shown);
        tour.expect(now == opened, format!("{shown}: the window is {now:?}, not {opened:?}"));
    }
    tour.press(&[ESCAPE]);
}

/// The width and the height of the window, which is in its place and cuts nothing, every rule of the page checked.
fn size_of_window(tour: &mut UiTour, showing: &str) -> Option<(f64, f64)> {
    tour.stop_in_any_size();
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_whole = shown.as_ref().is_some_and(|shown| shown.is_in_place && shown.cut.is_empty());
    tour.expect(is_whole, format!("showing {showing}, the window is cut or moved: {shown:?}"));
    shown.map(|shown| (shown.width, shown.height))
}
