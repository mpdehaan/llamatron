// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a clip of several patterns, its window Clip settings, and the button Words that it has once its track's
//! instrument is Speech, each in the pictures' window and in the least.

use llamatron_model::constants::tabs;
use llamatron_strings::text::labels::MSG_EXISTING_PATTERN_CHOICE;
use llamatron_strings::text::synths::MSG_OSCILLATORS_TAB;
use llamatron_ux::testing::constants::TEST_TRACK;

use crate::constants::{ADD, ARRANGE_KEY, ENTER, ESCAPE, LEAST_SIZE};
use crate::details::open_tests_clip;
use crate::lists::close_list;
use crate::tour::UiTour;

/// How many patterns are added to the clip's own.
const PATTERNS_ADDED: usize = 3;
const SPEECH: &str = "Speech";

fn show_at_both_sizes(tour: &mut UiTour, name: &str) {
    tour.stop_in_any_size();
    tour.name_look(name);
    tour.at_least_size(|tour| {
        tour.stop_in_any_size();
        tour.name_look(&format!("{name}{LEAST_SIZE}"));
    });
}

pub(crate) fn a_clips_page_shows_whole_at_both_sizes(tour: &mut UiTour) {
    close_list(tour);
    open_tests_clip(tour);
    for _ in 0..PATTERNS_ADDED {
        tour.press(&[ADD]);
        tour.click(MSG_EXISTING_PATTERN_CHOICE);
        tour.press(&[ENTER]);
    }
    show_at_both_sizes(tour, "a clip's page");
    tour.click(&tabs::CLIP_SETTINGS.label());
    show_at_both_sizes(tour, "a clip's settings");
    tour.press(&[ESCAPE, ARRANGE_KEY]);
    tour.open_track_page(TEST_TRACK);
    tour.click_type_on_tile(MSG_OSCILLATORS_TAB);
    tour.click(SPEECH);
    tour.press(&[ARRANGE_KEY]);
    open_tests_clip(tour);
    show_at_both_sizes(tour, "a speech clip's page");
}
