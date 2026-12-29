// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Roll and Grid used by the keys and the pointer as a person uses them, on the real page: PgUp and PgDn
//! move the Roll's cursor and its rows by an octave, and the Grid and the Kit to the section before and after; the
//! wheel and the bar of the Roll and of the Kit scroll their rows, the cursor staying until a key moves it.

use std::collections::BTreeMap;

use llamatron_math::Rational;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::window::keyboard_keys::KeyMessage;
use serde::Deserialize;

use crate::constants::{
    ARRANGE_KEY, ENTER, ESCAPE, JUMP, LARGER_TYPE, LEAST_SIZE, LEFT, RIGHT, SINGLE_CLICK,
    SMALLER_TYPE,
};
use crate::details::UiFieldBoxes;
use crate::lists::{choose_mode, PATTERNS};
use crate::tour::{UiTour, STEPS_TAB};
use crate::UiDoorStep;

const PAGE_DOWN: &str = "PageDown";
const PAGE_UP: &str = "PageUp";
/// Two Gs of a MIDI keyboard, notes of the pattern's scale, by their numbers and the names of their rows, and how hard
/// they are struck.
const HIGH_G: u8 = 103;
const HIGH_G_ROW: &str = "G6";
const LOW_G: u8 = 31;
const LOW_G_ROW: &str = "G0";
const STRUCK: u8 = 100;
const SPACE: &str = " ";
const STEP_UP: &str = "]";
/// The fields over the drawing, each of the upper line with the one under it, those the test steps, and how many values
/// it steps each through.
const FIELD_COLUMNS: [(&str, &str); 3] =
    [("Steps", TIME_FIELD), ("Step size", "Scale"), ("Kind", ENTRY_FIELD)];
const TIME_FIELD: &str = "Time";
const ENTRY_FIELD: &str = "Entry";
const DIRECTION_FIELD: &str = "Direction";
const CHORDS_FIELD: &str = "Chords from";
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
/// How many times the type is made larger at the least size for a kit's voices to need scrolling.
const STEPS_TO_SCROLL_A_KIT: usize = 3;
/// The word after the number of bars on the whole pattern drawn small over the Roll.
const OVERVIEW_BARS: &str = " bars ";
/// The tab of a pattern's page that draws the piano roll.
pub(crate) const ROLL_TAB: &str = "Roll";
/// More presses than a pattern's Roll has octaves.
const MOST_PRESSES: usize = 20;
/// The rows a person's one turn of the wheel scrolls in the test, and the quick turns it is made of.
const TURNED_ROWS: usize = 3;
const QUICK_TURNS: u32 = 6;
/// Turned past the rows, so that a row's exact height does not decide how many scroll.
const HALF_A_ROW: f64 = 0.5;
/// More rows than a Roll has, turned past its end.
const PAST_THE_END: f64 = 200.0;
/// The ends of the bar's track, as shares of its length, and less of it than a row takes.
const TRACK_START: f64 = 0.0;
const TRACK_END: f64 = 1.0;
const ALMOST_A_ROW: f64 = 0.01;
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

/// The bar of the Roll's rows or of a kit's voices: where its block starts and ends, as shares of its track, and whether
/// the bar is whole in the glass, right beside the grid's right side and level with the rows.
#[derive(Deserialize, Debug)]
pub(crate) struct UiBarShown {
    from: f64,
    to: f64,
    pub(crate) is_beside_rows: bool,
}

/// A pattern's tab as the page shows it: its first drawing's lines and the line its cursor is on, how far down the tab
/// box is scrolled and could be, whether the cursor is in view, its sections' headings, the bar of the rows, the
/// colors the cells of its chords' rows are painted in, each once, whether the cursor is on such a cell, and the notes
/// whose rows have an octave's line under them, over every shade.
#[derive(Deserialize, Debug)]
pub(crate) struct UiPatternOnPage {
    lines: Vec<String>,
    cursor_line: Option<usize>,
    scrolled: f64,
    most_scrolled: f64,
    pub(crate) is_cursor_in_view: bool,
    headings: Vec<UiHeadingShown>,
    pub(crate) bar: Option<UiBarShown>,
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

    /// The names of the rows on screen that a bar scrolls, from the top, under the steps' numbers: the Roll's notes, or a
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

    /// Where the bar's block starts and ends on its track.
    fn block(&self) -> (f64, f64) {
        self.bar.as_ref().map_or((f64::NAN, f64::NAN), |bar| (bar.from, bar.to))
    }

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
    the_wheel_scrolls_the_rows(tour, &format!("roll scrolled by the wheel{size}"));
    the_bar_scrolls_the_rows(tour, &format!("roll scrolled by its bar{size}"));
    a_key_played_scrolls_its_row_onto_the_roll(tour, size);
    tour.click(STEPS_TAB);
    page_keys_move_the_grid_by_a_section(tour, size);
    tour.click(ROLL_TAB);
    the_fields_over_the_drawing_are_in_columns(tour, size);
    a_kits_voices_scroll_as_the_rolls_rows_do(tour, size);
}

/// A kit's bar is beside its voices at either size, as long as all of them, for which the window has the room; in a
/// larger type at the least size it has not, and the wheel and the bar scroll them. PgDn goes to the first lane, and
/// PgUp back to the highest voice.
fn a_kits_voices_scroll_as_the_rolls_rows_do(tour: &mut UiTour, size: &str) {
    choose_mode(tour, PATTERNS);
    tour.click_row(KIT_PATTERN);
    tour.click(KIT_TAB);
    let opened = shown(tour);
    let is_beside = opened.bar.as_ref().is_some_and(|bar| bar.is_beside_rows);
    tour.expect(is_beside, format!("the Kit's bar is not beside its voices: {:?}", opened.bar));
    tour.picture_named(&format!("kit with its bar{size}"));
    let (from, to) = opened.block();
    let is_whole = from.abs() < ALMOST_A_ROW && (TRACK_END - to).abs() < ALMOST_A_ROW;
    tour.expect(is_whole, format!("the block of all voices is {from} to {to}"));
    if size == LEAST_SIZE {
        tour.press(&[LARGER_TYPE; STEPS_TO_SCROLL_A_KIT]);
        the_wheel_scrolls_the_rows(tour, "kit scrolled by the wheel larger type");
        the_bar_scrolls_the_rows(tour, "kit scrolled by its bar larger type");
        tour.press(&[SMALLER_TYPE; STEPS_TO_SCROLL_A_KIT]);
    }
    let lanes = pressed(tour, PAGE_DOWN).cursor_row();
    tour.expect(lanes.as_deref() == Some(FIRST_LANE), format!("PgDn goes to {lanes:?}"));
    let voices = pressed(tour, PAGE_UP);
    let is_highest = voices.cursor_row().as_deref() == voices.rows().first().copied();
    let is_at_start = voices.block().0.abs() < ALMOST_A_ROW;
    tour.expect(is_highest && is_at_start, format!("PgUp does not go to the top: {voices:?}"));
}

/// Where each field over the drawing starts, by its label, those of a narrow window's hidden columns left out.
fn field_starts(tour: &mut UiTour) -> BTreeMap<String, f64> {
    let boxes: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let shown = boxes.fields.into_iter().filter(|(_, place)| place.left > 0.0);
    shown.map(|(label, place)| (label, place.left)).collect()
}

/// Each field of the lower line starts where the one over it starts, Direction in a column of its own after them; and a
/// value stepped, however long it is, moves no field.
fn the_fields_over_the_drawing_are_in_columns(tour: &mut UiTour, size: &str) {
    let opened = field_starts(tour);
    for (upper, lower) in FIELD_COLUMNS {
        let (above, below) = (opened.get(upper), opened.get(lower));
        let is_lined_up = above == below;
        tour.expect(is_lined_up, format!("{upper} starts at {above:?}, {lower} at {below:?}"));
    }
    let is_apart = opened.get(DIRECTION_FIELD) != opened.get(ENTRY_FIELD);
    tour.expect(is_apart || size == LEAST_SIZE, format!("Direction has no column: {opened:?}"));
    if size != LEAST_SIZE {
        the_rolls_own_fields_are_on_the_lower_line(tour);
    }
    for label in [TIME_FIELD, ENTRY_FIELD] {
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
    tour.picture_named(&format!("roll with its fields stepped{size}"));
}

/// Chords from and Compare with are on the line of Time, in a window that shows them beside the other fields.
fn the_rolls_own_fields_are_on_the_lower_line(tour: &mut UiTour) {
    let boxes: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    let line = boxes.fields.get(TIME_FIELD).map(|place| place.top);
    for label in [CHORDS_FIELD, COMPARE_FIELD] {
        let top = boxes.fields.get(label).map(|place| place.top);
        tour.expect(top == line, format!("{label} is at {top:?}, not on Time's line, {line:?}"));
    }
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

/// The rows turned past an end by the wheel: the last ones that way stay on screen, the bar's block at that end.
fn turned_to_end(tour: &mut UiTour, lines: f64) -> UiPatternOnPage {
    let shown: UiPatternOnPage = tour.ask(&UiDoorStep::TurnWheel { lines, turns: 1 });
    let (from, to) = shown.block();
    let gap = if lines > 0.0 { TRACK_END - to } else { from };
    tour.expect(
        gap.abs() < ALMOST_A_ROW,
        format!("{lines} rows leave the block at {from} to {to}"),
    );
    shown
}

/// The wheel scrolls the rows as far as it turned, quick turns one after another together, and no further than the last
/// row either way; the cursor stays on its row, off screen where that is, and the next key that moves it brings its row
/// back.
fn the_wheel_scrolls_the_rows(tour: &mut UiTour, picture: &str) {
    turned_to_end(tour, -PAST_THE_END);
    let cursor = pressed(tour, RIGHT).cursor_row();
    let top = turned_to_end(tour, -PAST_THE_END);
    let lines = TURNED_ROWS as f64 + HALF_A_ROW;
    let turned: UiPatternOnPage = tour.ask(&UiDoorStep::TurnWheel { lines, turns: QUICK_TURNS });
    let (before, after) = (top.rows(), turned.rows());
    let is_scrolled = before.len() == after.len() && before.get(TURNED_ROWS) == after.first();
    tour.expect(is_scrolled, format!("the wheel turned {TURNED_ROWS} rows: {before:?}, {after:?}"));
    let is_beside = turned.bar.as_ref().is_some_and(|bar| bar.is_beside_rows);
    tour.expect(is_beside, format!("the bar is not beside the rows: {:?}", turned.bar));
    tour.picture_named(picture);
    turned_to_end(tour, PAST_THE_END);
    let back = pressed(tour, LEFT).cursor_row();
    tour.expect(cursor == back, format!("the wheel moved the cursor from {cursor:?} to {back:?}"));
}

/// The bar beside the rows: a click on its track shows the rows there, its block dragged scrolls them to either end,
/// and the cursor stays on its row.
fn the_bar_scrolls_the_rows(tour: &mut UiTour, picture: &str) {
    let cursor = shown(tour).cursor_row();
    for (from, to) in [(TRACK_END, TRACK_END), (TRACK_START, TRACK_START)] {
        let clicked: UiPatternOnPage = tour.ask(&UiDoorStep::DragBar { from, to });
        let (start, end) = clicked.block();
        let is_there = start - ALMOST_A_ROW < from && from < end + ALMOST_A_ROW;
        tour.expect(is_there, format!("a click at {from} leaves the block at {start} to {end}"));
    }
    let top = shown(tour);
    let dragged: UiPatternOnPage =
        tour.ask(&UiDoorStep::DragBar { from: ALMOST_A_ROW, to: TRACK_END });
    let is_at_end = TRACK_END - dragged.block().1 < ALMOST_A_ROW;
    tour.expect(is_at_end, format!("the block dragged down stops at {:?}", dragged.block()));
    let is_scrolled = top.rows().first() != dragged.rows().first();
    tour.expect(is_scrolled, format!("the block dragged leaves {:?}", dragged.rows()));
    tour.picture_named(picture);
    let back = pressed(tour, RIGHT).cursor_row();
    tour.expect(cursor == back, format!("the bar moved the cursor from {cursor:?} to {back:?}"));
}

/// A key of a MIDI keyboard pressed and let go, and what the page then shows.
fn played(tour: &mut UiTour, note: u8) -> UiPatternOnPage {
    let message =
        |status| KeyMessage::from_bytes(&[status, note, STRUCK]).expect("a key's message");
    let keys = [message(NOTE_ON), message(NOTE_OFF)];
    tour.door_window(move |window| keys.into_iter().for_each(|key| window.take_key(key)));
    tour.ask(&UiDoorStep::DescribedAgain)
}

/// A key played on a MIDI keyboard whose row is off screen, above the rows shown or under them, scrolls the Roll until
/// its row is on screen, and the cursor stays on its note.
fn a_key_played_scrolls_its_row_onto_the_roll(tour: &mut UiTour, size: &str) {
    turned_to_end(tour, -PAST_THE_END);
    let cursor = pressed(tour, LEFT).cursor_note();
    for (note, name) in [(HIGH_G, HIGH_G_ROW), (LOW_G, LOW_G_ROW)] {
        turned_to_end(tour, if note == HIGH_G { PAST_THE_END } else { -PAST_THE_END });
        let shown = played(tour, note);
        let is_shown = shown.notes().contains(&name);
        tour.expect(is_shown, format!("{name} played is not on screen: {:?}", shown.notes()));
    }
    tour.picture_named(&format!("roll scrolled to a key played{size}"));
    let back = pressed(tour, RIGHT).cursor_note();
    tour.expect(cursor == back, format!("a key moved the cursor from {cursor:?} to {back:?}"));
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
