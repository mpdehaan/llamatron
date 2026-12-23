// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Roll and Grid used by the keys and the pointer as a person uses them, on the real page: PgUp and PgDn
//! move the Roll's cursor and its rows by an octave, and the Grid to the section before and after.

use llamatron_ux::description::arrange::UiArrangeDescription;
use serde::Deserialize;

use crate::constants::{ARRANGE_KEY, ENTER, JUMP, SINGLE_CLICK};
use crate::tour::{UiTour, STEPS_TAB};
use crate::wizard_steps::LEAST_SIZE;
use crate::UiDoorStep;

const PAGE_DOWN: &str = "PageDown";
const PAGE_UP: &str = "PageUp";
const SPACE: &str = " ";
/// The tab of a pattern's page that draws the piano roll.
const ROLL_TAB: &str = "Roll";
/// More presses than a pattern's Roll has octaves.
const MOST_PRESSES: usize = 20;
/// Less than half a line of text, for the fractions of a pixel in a measure in lines.
const ALMOST_A_LINE: f64 = 0.4;

/// A section's heading of the Grid: its marked title, how many lines it is under the tab box's top, and whether the
/// cursor is on it.
#[derive(Deserialize, Debug, Clone, PartialEq)]
struct UiHeadingShown {
    title: String,
    lines_under_top: f64,
    has_cursor: bool,
}

impl UiHeadingShown {
    /// The section's name, without the mark of whether it is open.
    fn name(&self) -> &str {
        self.title.split_once(' ').map_or(&self.title, |(_, name)| name)
    }
}

/// A pattern's tab as the page shows it: its first drawing's lines and the line its cursor is on, how far down the tab
/// box is scrolled and could be, whether the cursor is in view, and its sections' headings.
#[derive(Deserialize, Debug)]
struct UiPatternOnPage {
    lines: Vec<String>,
    cursor_line: Option<usize>,
    scrolled: f64,
    most_scrolled: f64,
    is_cursor_in_view: bool,
    headings: Vec<UiHeadingShown>,
}

impl UiPatternOnPage {
    /// The note's name the cursor's row is labelled with.
    fn cursor_note(&self) -> Option<String> {
        self.lines.get(self.cursor_line?)?.split_whitespace().next().map(str::to_string)
    }

    /// The heading the cursor is on.
    fn cursor_heading(&self) -> Option<&UiHeadingShown> {
        self.headings.iter().find(|heading| heading.has_cursor)
    }

    /// Whether the tab box is scrolled as far as it goes.
    fn is_at_end(&self) -> bool {
        self.scrolled + 1.0 >= self.most_scrolled
    }
}

fn shown(tour: &mut UiTour) -> UiPatternOnPage {
    tour.ask(&UiDoorStep::PatternShown)
}

/// What a key pressed leaves the page showing, the cursor in view.
fn pressed(tour: &mut UiTour, key: &str) -> UiPatternOnPage {
    tour.press(&[key]);
    let shown = shown(tour);
    tour.expect(shown.is_cursor_in_view, format!("{key} leaves the cursor out of view: {shown:?}"));
    shown
}

/// A note's name a number of octaves higher, as "G4" for "G3".
fn octaves_above(note: &str, by: i64) -> String {
    let (name, octave) = note.split_at(note.len() - 1);
    let octave: i64 = octave.parse().expect("a row's note ends in its octave");
    format!("{name}{}", octave + by)
}

/// The page of the first clip's pattern opened from Arrange, on its Roll.
fn open_first_pattern(tour: &mut UiTour, arrange: &UiArrangeDescription) {
    let clip = arrange.scenes[0].cells.iter().find(|cell| cell.clip.is_some());
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip.expect("the tests' set has a clip").target, SINGLE_CLICK);
    tour.press(&[ENTER, JUMP]);
    tour.click(ROLL_TAB);
}

/// A pattern's page used at the pictures' size of the window and at its least.
pub(crate) fn a_patterns_page_is_used_at_both_sizes(tour: &mut UiTour) {
    a_patterns_page_is_used_as_a_person_uses_it(tour, "");
    tour.at_least_size(|tour| a_patterns_page_is_used_as_a_person_uses_it(tour, LEAST_SIZE));
}

fn a_patterns_page_is_used_as_a_person_uses_it(tour: &mut UiTour, size: &str) {
    open_first_pattern(tour, &crate::test_arrange());
    page_keys_move_the_roll_by_an_octave(tour, size);
    tour.click(STEPS_TAB);
    page_keys_move_the_grid_by_a_section(tour, size);
}

/// PgUp puts the cursor on the same note an octave higher and the rows on screen climb as far, the cursor's row staying
/// where it is on screen; PgDn goes back; and at the ends both stop on the last row, still on screen.
fn page_keys_move_the_roll_by_an_octave(tour: &mut UiTour, size: &str) {
    let opened = shown(tour);
    let note = opened.cursor_note().expect("the Roll opens with its cursor on a note");
    for (key, by) in [(PAGE_UP, 1), (PAGE_DOWN, 0), (PAGE_DOWN, -1)] {
        let moved = pressed(tour, key);
        let (on, expected) = (moved.cursor_note(), octaves_above(&note, by));
        let is_there = on.as_ref() == Some(&expected);
        tour.expect(is_there, format!("{key} goes to {on:?}, not {expected}"));
        let is_level = moved.cursor_line == opened.cursor_line;
        tour.expect(is_level, format!("{key} moves the cursor on screen: {moved:?}"));
    }
    tour.picture_named(&format!("roll an octave down{size}"));
    for key in [PAGE_UP, PAGE_DOWN] {
        tour.press(&[key; MOST_PRESSES]);
        let [end, after] = [key, key].map(|key| pressed(tour, key).cursor_note());
        let is_at_end = end.is_some() && end == after;
        tour.expect(is_at_end, format!("{key} goes from the last row {end:?} to {after:?}"));
    }
}

/// Each PgDn puts the cursor on the next section's heading and scrolls the page until that heading is at its top, or
/// the page is at its end, and one more goes to the last row, once the last section is open; each PgUp goes back so, and
/// at last the page is at its top again.
fn page_keys_move_the_grid_by_a_section(tour: &mut UiTour, size: &str) {
    let titles: Vec<String> = shown(tour).headings.iter().map(|it| it.name().to_string()).collect();
    for title in &titles {
        let moved = pressed(tour, PAGE_DOWN);
        let on = moved.cursor_heading();
        let is_there = on.is_some_and(|heading| heading.name() == title);
        tour.expect(is_there, format!("PgDn goes to {on:?}, not {title}"));
        let is_on_top = on.is_some_and(|heading| heading.lines_under_top.abs() < ALMOST_A_LINE);
        let is_scrolled = is_on_top || moved.is_at_end();
        tour.expect(is_scrolled, format!("PgDn leaves {title} down the page: {moved:?}"));
        if titles.first() == Some(title) {
            tour.picture_named(&format!("grid at its first section{size}"));
        }
    }
    tour.press(&[SPACE]);
    let last = pressed(tour, PAGE_DOWN);
    tour.expect(last.cursor_heading().is_none(), format!("PgDn past the last section: {last:?}"));
    for title in titles.iter().rev() {
        let moved = pressed(tour, PAGE_UP);
        let on = moved.cursor_heading();
        let is_there = on.is_some_and(|heading| heading.name() == title);
        tour.expect(is_there, format!("PgUp goes to {on:?}, not {title}"));
    }
    let first = pressed(tour, PAGE_UP);
    let is_at_top = first.scrolled == 0.0 && first.cursor_heading().is_none();
    tour.expect(is_at_top, format!("PgUp from the first section stops at {first:?}"));
}
