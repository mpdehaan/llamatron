// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Roll and Kit used by the keys and the pointer as a person uses them, on the real page: PgUp and PgDn
//! move the Roll's cursor and its rows by an octave, and the Kit's between its voices and its lanes; the wheel and the
//! map beside the rows of the Roll and of the Kit scroll them, the cursor staying until a key moves it.

use std::collections::BTreeMap;

use llamatron_math::Rational;
use llamatron_ux::description::arrange::UiArrangeDescription;
use serde::Deserialize;

use crate::constants::{ARRANGE_KEY, ENTER, ESCAPE, JUMP, LEAST_SIZE, LEFT, RIGHT, SINGLE_CLICK};
use crate::details::UiFieldBoxes;
use crate::lists::{choose_mode, PATTERNS};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The scene of the tests' set whose chords are all of the scale, by its place among the scenes from 0.
const SCENE_IN_SCALE: usize = 2;
const PAGE_DOWN: &str = "PageDown";
const PAGE_UP: &str = "PageUp";
const STEP_UP: &str = "]";
/// The fields over the drawing, each of the upper line with the one under it, those the test steps, and how many values
/// it steps each through.
const FIELD_COLUMNS: [(&str, &str); 2] = [("Steps", TIME_FIELD), (GROUPING_FIELD, "Scale")];
const TIME_FIELD: &str = "Time";
const GROUPING_FIELD: &str = "Grouping";
pub(crate) const CHORDS_FIELD: &str = "Chords from";
const COMPARE_FIELD: &str = "Compare with";
const STEPPED_VALUES: usize = 4;
/// The heading of the line of the steps' numbers.
pub(crate) const STEP_HEADING: &str = "Step ";
/// What is between a row's name and what is after it.
const NAME_GAP: &str = "  ";
/// A kit's pattern of the tests' set, the tab that draws its voices, and the first of the lanes under them.
const KIT_PATTERN: &str = "busy beat";
const KIT_TAB: &str = "Kit";
const FIRST_LANE: &str = "Velocity";
/// The word after the number of bars on the whole pattern drawn small over the Roll.
const OVERVIEW_BARS: &str = " bars ";
/// The tab of a pattern's page that draws the piano roll.
pub(crate) const ROLL_TAB: &str = "Roll";
/// More presses than a pattern's Roll has octaves.
const MOST_PRESSES: usize = 20;
/// The rows a person's one turn of the wheel scrolls in the test, no more than a kit has out of view at the least size,
/// and the quick turns it is made of.
const TURNED_ROWS: usize = 2;
const QUICK_TURNS: u32 = 6;
/// Turned past the rows, so that a row's exact height does not decide how many scroll.
const HALF_A_ROW: f64 = 0.5;
/// More rows than a Roll has, turned past its end.
const PAST_THE_END: f64 = 200.0;
/// The ends of the map, as shares of its height, and less of it than a row takes.
const MAP_TOP: f64 = 0.0;
const MAP_FOOT: f64 = 1.0;
const ALMOST_A_ROW: f64 = 0.01;

/// The map of the Roll's rows or of a kit's voices: where the part on screen starts and ends, as shares of the map, and
/// whether the map is whole in the glass, right beside the grid's right side and level with the rows.
#[derive(Deserialize, Debug)]
pub(crate) struct UiRowsMapShown {
    from: f64,
    to: f64,
    pub(crate) is_beside_rows: bool,
}

/// A pattern's tab as the page shows it: its drawing's lines and the line its cursor is on, whether the cursor is in
/// view, the map of the rows, the colors the cells of its chords' rows are painted in, each once, whether the cursor is
/// on such a cell, and the notes whose rows have an octave's line under them, over every shade.
#[derive(Deserialize, Debug)]
pub(crate) struct UiPatternOnPage {
    lines: Vec<String>,
    cursor_line: Option<usize>,
    pub(crate) is_cursor_in_view: bool,
    pub(crate) rows_map: Option<UiRowsMapShown>,
    pub(crate) chord_shades: Vec<String>,
    pub(crate) is_cursor_on_chord: bool,
    pub(crate) octave_rows: Vec<String>,
}

impl UiPatternOnPage {
    /// The notes' names of the Roll's rows on screen, highest first: a name ends in its octave.
    pub(crate) fn notes(&self) -> Vec<&str> {
        let names = self.lines.iter().filter_map(|line| line.split_whitespace().next());
        names.filter(|name| name.starts_with(char::is_alphabetic)).filter(ends_in_octave).collect()
    }

    /// The names of the rows on screen that the map scrolls, from the top, under the steps' numbers: the Roll's notes, or a
    /// kit's voices, which end over its lanes.
    fn rows(&self) -> Vec<&str> {
        let numbers = self.lines.iter().position(|line| line.trim().starts_with(STEP_HEADING));
        let under = numbers.map_or(self.lines.len(), |line| line + 1);
        let names = self.lines.iter().skip(under).map(|line| row_name(line));
        names.take_while(|name| !name.is_empty() && *name != FIRST_LANE).collect()
    }

    /// The name of the row the cursor is on; none where that row is off screen.
    fn cursor_row(&self) -> Option<String> {
        self.lines.get(self.cursor_line?).map(|line| row_name(line).to_string())
    }

    /// The numbers over the Roll's steps on screen, from the left.
    pub(crate) fn step_numbers(&self) -> Vec<String> {
        let numbers = self.lines.iter().find_map(|line| line.trim().strip_prefix(STEP_HEADING));
        numbers.unwrap_or_default().split_whitespace().map(str::to_string).collect()
    }

    /// The line of the drawing the whole pattern small starts on, which says how many bars it has, and the last column
    /// of the drawing from there down; none where the window has no room for it.
    pub(crate) fn overview_end(&self) -> Option<(u32, u32)> {
        let line = self.lines.iter().position(|line| line.contains(OVERVIEW_BARS))?;
        let drawn = self.lines.iter().skip(line);
        let columns = drawn.map(|line| line.trim_end().chars().count()).max()?;
        Some((line as u32, columns.saturating_sub(1) as u32))
    }

    /// Where the part on screen starts and ends on the map.
    fn part_on_screen(&self) -> (f64, f64) {
        self.rows_map.as_ref().map_or((f64::NAN, f64::NAN), |map| (map.from, map.to))
    }

    /// Whether the map of the rows is right beside them.
    pub(crate) fn is_map_beside_rows(&self) -> bool {
        self.rows_map.as_ref().is_some_and(|map| map.is_beside_rows)
    }

    /// The note's name the cursor's row is labelled with.
    fn cursor_note(&self) -> Option<String> {
        self.lines.get(self.cursor_line?)?.split_whitespace().next().map(str::to_string)
    }
}

pub(crate) fn shown(tour: &mut UiTour) -> UiPatternOnPage {
    tour.ask(&UiDoorStep::PatternShown)
}

/// Whether a word ends in an octave's number, as a row's note does.
fn ends_in_octave(word: &&str) -> bool {
    word.ends_with(|letter: char| letter.is_ascii_digit())
}

/// The name a row's line starts with, after the mark of the row whose hits a kit's lanes show.
fn row_name(line: &str) -> &str {
    let name = line.trim_start_matches(|letter: char| !letter.is_alphanumeric());
    name.split(NAME_GAP).next().unwrap_or_default()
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
    let octave: i64 = Rational::parse_whole(octave).expect("a row's note ends in its octave");
    format!("{name}{}", octave + by)
}

/// The page of the pattern of the first clip of a scene, whose Roll has the same rows in each octave, opened from
/// Arrange, on its Roll.
fn open_first_pattern(tour: &mut UiTour, arrange: &UiArrangeDescription) {
    let clip = arrange.scenes[SCENE_IN_SCALE].cells.iter().find(|cell| cell.clip.is_some());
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
    the_wheel_scrolls_the_rows(tour, &format!("roll scrolled by the wheel{size}"));
    the_map_scrolls_the_rows(tour, &format!("roll scrolled by its map{size}"));
    the_fields_over_the_drawing_are_in_columns(tour, size);
    a_kits_voices_scroll_as_the_rolls_rows_do(tour, size);
}

/// A kit's map is beside its voices at either size: at the pictures' size all of it is on screen, for which the window
/// has the room; at the least size it has not, and the wheel and the map scroll them. PgDn goes to the first lane, and
/// PgUp back to the highest voice.
fn a_kits_voices_scroll_as_the_rolls_rows_do(tour: &mut UiTour, size: &str) {
    choose_mode(tour, PATTERNS);
    tour.click_row(KIT_PATTERN);
    tour.click(KIT_TAB);
    let opened = shown(tour);
    let is_beside = opened.is_map_beside_rows();
    tour.expect(is_beside, format!("the Kit's map is not beside its voices: {opened:?}"));
    tour.name_look(&format!("kit with its map{size}"));
    if size == LEAST_SIZE {
        the_wheel_scrolls_the_rows(tour, &format!("kit scrolled by the wheel{size}"));
        the_map_scrolls_the_rows(tour, &format!("kit scrolled by its map{size}"));
    } else {
        let (from, to) = opened.part_on_screen();
        let is_whole = from.abs() < ALMOST_A_ROW && (MAP_FOOT - to).abs() < ALMOST_A_ROW;
        tour.expect(is_whole, format!("the part on screen of all voices is {from} to {to}"));
    }
    let lanes = pressed(tour, PAGE_DOWN).cursor_row();
    tour.expect(lanes.as_deref() == Some(FIRST_LANE), format!("PgDn goes to {lanes:?}"));
    let voices = pressed(tour, PAGE_UP);
    let is_highest = voices.cursor_row().as_deref() == voices.rows().first().copied();
    let is_at_start = voices.part_on_screen().0.abs() < ALMOST_A_ROW;
    tour.expect(is_highest && is_at_start, format!("PgUp does not go to the top: {voices:?}"));
}

/// Where each field over the drawing starts, by its label, those of a narrow window's hidden columns left out.
fn field_starts(tour: &mut UiTour) -> BTreeMap<String, f64> {
    let boxes: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let shown = boxes.fields.into_iter().filter(|(_, place)| place.left > 0.0);
    shown.map(|(label, place)| (label, place.left)).collect()
}

/// Each field of the lower line starts where the one over it starts; and a value stepped, however long it is, moves no
/// field.
fn the_fields_over_the_drawing_are_in_columns(tour: &mut UiTour, size: &str) {
    let opened = field_starts(tour);
    for (upper, lower) in FIELD_COLUMNS {
        let (above, below) = (opened.get(upper), opened.get(lower));
        let is_lined_up = above == below;
        tour.expect(is_lined_up, format!("{upper} starts at {above:?}, {lower} at {below:?}"));
    }
    the_rolls_own_fields_are_side_by_side(tour);
    for label in [TIME_FIELD, GROUPING_FIELD] {
        tour.click(label);
        tour.press(&[ESCAPE]);
        let clicked = field_starts(tour);
        for _ in 0..STEPPED_VALUES {
            tour.press(&[STEP_UP]);
            let stepped = field_starts(tour);
            let is_in_place = clicked == stepped;
            tour.expect(is_in_place, format!("{label} stepped moves {clicked:?} to {stepped:?}"));
        }
    }
    tour.name_look(&format!("roll with its fields stepped{size}"));
}

/// Chords from and Compare with are both shown, one beside the other on one line, however wide the window is.
fn the_rolls_own_fields_are_side_by_side(tour: &mut UiTour) {
    let boxes: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let places = [CHORDS_FIELD, COMPARE_FIELD].map(|label| boxes.fields.get(label));
    let are_beside = matches!(places, [Some(chords), Some(compared)]
        if chords.top == compared.top && 0.0 < chords.left && chords.left < compared.left);
    tour.expect(are_beside, format!("Chords from and Compare with are at {places:?}"));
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
    tour.name_look(&format!("roll an octave down{size}"));
    for key in [PAGE_UP, PAGE_DOWN] {
        tour.press(&[key; MOST_PRESSES]);
        let [end, after] = [key, key].map(|key| pressed(tour, key).cursor_note());
        let is_at_end = end.is_some() && end == after;
        tour.expect(is_at_end, format!("{key} goes from the last row {end:?} to {after:?}"));
    }
}

/// The rows turned past an end by the wheel: the last ones that way stay on screen, the map's light part at that end.
fn turned_to_end(tour: &mut UiTour, lines: f64) -> UiPatternOnPage {
    let shown: UiPatternOnPage = tour.ask(&UiDoorStep::TurnWheel { lines, turns: 1 });
    let (from, to) = shown.part_on_screen();
    let gap = if lines > 0.0 { MAP_FOOT - to } else { from };
    tour.expect(
        gap.abs() < ALMOST_A_ROW,
        format!("{lines} rows leave the part on screen at {from} to {to}"),
    );
    shown
}

/// The wheel scrolls the rows as far as it turned, quick turns one after another together, and no further than the last
/// row either way; the cursor stays on its row, off screen where that is, and the next key that moves it brings its row
/// back.
fn the_wheel_scrolls_the_rows(tour: &mut UiTour, look: &str) {
    turned_to_end(tour, -PAST_THE_END);
    let cursor = pressed(tour, RIGHT).cursor_row();
    let top = turned_to_end(tour, -PAST_THE_END);
    let lines = TURNED_ROWS as f64 + HALF_A_ROW;
    let turned: UiPatternOnPage = tour.ask(&UiDoorStep::TurnWheel { lines, turns: QUICK_TURNS });
    let (before, after) = (top.rows(), turned.rows());
    let is_scrolled = before.len() == after.len() && before.get(TURNED_ROWS) == after.first();
    tour.expect(is_scrolled, format!("the wheel turned {TURNED_ROWS} rows: {before:?}, {after:?}"));
    let is_beside = turned.is_map_beside_rows();
    tour.expect(is_beside, format!("the map is not beside the rows: {turned:?}"));
    tour.name_look(look);
    turned_to_end(tour, PAST_THE_END);
    let back = pressed(tour, LEFT).cursor_row();
    tour.expect(cursor == back, format!("the wheel moved the cursor from {cursor:?} to {back:?}"));
}

/// The map beside the rows: a click on it shows the rows there, its light part dragged scrolls them to either end, and
/// the cursor stays on its row.
fn the_map_scrolls_the_rows(tour: &mut UiTour, look: &str) {
    let cursor = shown(tour).cursor_row();
    for (from, to) in [(MAP_FOOT, MAP_FOOT), (MAP_TOP, MAP_TOP)] {
        let clicked: UiPatternOnPage = tour.ask(&UiDoorStep::DragMap { from, to });
        let (start, end) = clicked.part_on_screen();
        let is_there = start - ALMOST_A_ROW < from && from < end + ALMOST_A_ROW;
        tour.expect(is_there, format!("a click at {from} shows the part from {start} to {end}"));
    }
    let top = shown(tour);
    let dragged: UiPatternOnPage =
        tour.ask(&UiDoorStep::DragMap { from: ALMOST_A_ROW, to: MAP_FOOT });
    let end = dragged.part_on_screen().1;
    tour.expect(MAP_FOOT - end < ALMOST_A_ROW, format!("the part dragged down stops at {end}"));
    let is_scrolled = top.rows().first() != dragged.rows().first();
    tour.expect(is_scrolled, format!("the part dragged leaves {:?}", dragged.rows()));
    tour.name_look(look);
    let back = pressed(tour, RIGHT).cursor_row();
    tour.expect(cursor == back, format!("the map moved the cursor from {cursor:?} to {back:?}"));
}
