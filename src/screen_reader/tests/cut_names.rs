// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A name drawn cut short with an ellipsis, as a narrow column draws it, is found as a person reads it, and a cut that
//! could be either of two names is found as neither.

use llamatron_screen_reader::interface::{Arrow, Marks, Regions, ScreenImage, Screenable};
use llamatron_screen_reader::reader::Screen;

#[path = "cut_names/constants.rs"]
mod constants;

use constants::{AMP_CLEAN, BASS, WOBBLE_LEAD};

const MARKS: Marks = Marks {
    cursor: "❯ ",
    bottom_left: "└",
    double_top_left: "╔",
    double_top_right: "╗",
    double_bottom_left: "╚",
    bar: "│",
    double_bar: "║",
    heavy_bar: "┃",
};

/// A made-up screen of fixed lines, which no key changes.
struct FixedScreen(Vec<&'static str>);

impl Screenable for FixedScreen {
    fn drawn(&self) -> ScreenImage {
        let lines = self.0.iter().map(|line| line.to_string()).collect();
        ScreenImage { lines, cursor: None, regions: Regions::default() }
    }

    fn press_key(&mut self, _key: &str) {}

    fn arrow_key(&self, _arrow: Arrow) -> &'static str {
        ""
    }

    fn marks(&self) -> Marks {
        MARKS
    }
}

/// A row of Arrange's track names: a name drawn whole, and a name cut short in its column.
fn track_names() -> Screen {
    Screen::of(&FixedScreen(vec!["│ bass         │ wobble le…   │"]))
}

#[test]
fn a_name_drawn_whole_is_found_where_it_is_drawn() {
    let bass_column = 2;
    assert_eq!(track_names().place_of_name(BASS), Some((0, bass_column)));
}

#[test]
fn a_name_cut_short_is_found_by_its_drawn_start() {
    let wobble_column = 17;
    assert_eq!(track_names().place_of_name(WOBBLE_LEAD), Some((0, wobble_column)));
}

#[test]
fn a_name_inside_a_longer_word_is_passed_over() {
    let screen = Screen::of(&FixedScreen(vec!["set: complex_bass_chain.yml", "│ bass         │"]));
    let bass_column = 2;
    assert_eq!(screen.place_of_name(BASS), Some((1, bass_column)));
}

#[test]
fn the_short_start_of_another_name_is_not_the_name() {
    let screen = Screen::of(&FixedScreen(vec!["│ env sid a…   │"]));
    assert_eq!(screen.place_of_name(AMP_CLEAN), None);
}

#[test]
fn a_cut_drawn_in_two_places_is_found_as_neither() {
    let screen = Screen::of(&FixedScreen(vec!["│ wobble le…   │ wobble le…   │"]));
    assert_eq!(screen.place_of_name(WOBBLE_LEAD), None);
}

#[test]
fn a_cut_inside_another_word_is_not_the_name() {
    let screen = Screen::of(&FixedScreen(vec!["│ the wobble…   │ awobble le…  │"]));
    let word_start_column = 6;
    assert_eq!(screen.place_of_name(WOBBLE_LEAD), Some((0, word_start_column)));
}
