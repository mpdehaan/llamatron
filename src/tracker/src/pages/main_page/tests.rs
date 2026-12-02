// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `main_page`.

use super::*;
use crate::document::Document;
use crate::main::tracker::Tracker;
use crate::page_core::app::{LARGE_HEIGHT, LARGE_WIDTH, SMALL_HEIGHT, SMALL_WIDTH};
use crate::preferences::track_instrument::new_track_instrument;
use crate::preferences::TrackInstrumentDefault;
use crate::testing::screen_reader::Screen;

/// The main screen as a person reads it: every page it opens is named in exactly one cell, at the smallest size and
/// a large one, so that no cell is drawn twice and none is missing.
#[test]
fn the_main_screen_names_each_page_once() {
    let fluidsynth_installed = false;
    let synth = |drum: bool| {
        new_track_instrument(
            TrackInstrumentDefault::BuiltIn,
            drum,
            fluidsynth_installed,
            None,
        )
    };
    let (melodic, drum) = (false, true);
    let mut tracker =
        Tracker::new(Document::new_set(synth(melodic), synth(drum)).expect("a new set"));
    let pages = [
        labels::PageName::ARRANGE,
        labels::PageName::SONGS,
        labels::PageName::PATTERNS,
        labels::PageName::SCALES,
        labels::PageName::GENERATORS,
        labels::PageName::DRAWS,
        labels::PageName::GROOVES,
        labels::PageName::INSTRUMENTS,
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
