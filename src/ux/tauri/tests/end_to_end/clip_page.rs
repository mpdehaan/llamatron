// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a clip of several patterns, its window Clip settings, and the button Words that it has once its track's
//! instrument is Speech, each in the pictures' window and in the least, and in the least each box under the notes.

use llamatron_model::constants::tabs;
use llamatron_strings::marks::{MSG_MORE_ABOVE, MSG_MORE_BELOW};
use llamatron_strings::text::labels::MSG_EXISTING_PATTERN_CHOICE;
use llamatron_strings::text::synths::MSG_OSCILLATORS_TAB;
use llamatron_ux::testing::constants::TEST_TRACK;
use llamatron_ux::testing::live_pages::details;
use llamatron_ux::testing::roll::UiPatternGridShown;
use llamatron_ux::window::UiWindow;

use crate::constants::{ADD, ARRANGE_KEY, ENTER, ESCAPE, LEAST_SIZE};
use crate::details::open_tests_clip;
use crate::lists::close_list;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// How many patterns are added to the clip's own.
const PATTERNS_ADDED: usize = 3;
const SPEECH: &str = "Speech";
/// The page in the names of the pictures.
const CLIPS_PAGE: &str = "a clip's page";

fn show_at_both_sizes(tour: &mut UiTour, name: &str) {
    tour.stop_in_any_size();
    tour.name_look(name);
    tour.at_least_size(|tour| {
        tour.stop_in_any_size();
        tour.name_look(&format!("{name}{LEAST_SIZE}"));
    });
}

/// The rows of notes on screen, and whether the box under them has a row out of sight.
fn rows_beside_box(window: &UiWindow) -> Option<(usize, bool)> {
    let grid = details(window)?.grid?.drawing;
    let is_marked = |line: &String| {
        [MSG_MORE_ABOVE, MSG_MORE_BELOW].iter().any(|mark| line.trim_start().starts_with(mark))
    };
    let notes = UiPatternGridShown::new(&grid)?.rows().len();
    Some((notes, grid.lines.iter().any(is_marked)))
}

/// In the smallest window each box under the notes of a page shows all of its rows, with a row of the notes or more over
/// them.
pub(crate) fn every_box_shows_whole_under_the_notes(tour: &mut UiTour, page: &str) {
    let buttons: Vec<String> = tour.ask(&UiDoorStep::BoxButtons);
    tour.expect(!buttons.is_empty(), "no button is under the notes");
    for button in &buttons {
        tour.click_box_button(button);
        tour.stop_in_any_size();
        let shown = tour.door_window(|window| rows_beside_box(window));
        let is_whole = shown.is_some_and(|(notes, has_hidden_row)| notes > 0 && !has_hidden_row);
        tour.expect(
            is_whole,
            format!("{page}: {button} has a row out of sight, or no notes: {shown:?}"),
        );
        tour.name_look(&format!("{page} with {button} open{LEAST_SIZE}"));
        tour.click_box_button(button);
    }
}

pub(crate) fn a_clips_page_shows_whole_at_both_sizes(tour: &mut UiTour) {
    close_list(tour);
    open_tests_clip(tour);
    for _ in 0..PATTERNS_ADDED {
        tour.press(&[ADD]);
        tour.click(MSG_EXISTING_PATTERN_CHOICE);
        tour.press(&[ENTER]);
    }
    show_at_both_sizes(tour, CLIPS_PAGE);
    tour.at_least_size(|tour| every_box_shows_whole_under_the_notes(tour, CLIPS_PAGE));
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
