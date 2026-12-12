// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the drawn screen and presses keys, as a person would. Each move comes in two forms: one that says whether it
//! arrived, for a tool, and one that fails the test when it does not, for a test.

use llamatron_strings::text::{fill, marks};
use llamatron_strings::{legends, named};

use crate::interface::{Area, Arrow, LegendKey, Marks, Regions, Screenable};

const SOUGHT_JOIN: &str = ", ";
const MAX_PRESSES: usize = 60;
/// A cut of a one-word name keeps at least half of it, rounded up: its length divided by this.
const HALVES: usize = 2;
const COLUMN_GAP: &str = "  ";

pub struct Screen {
    lines: Vec<String>,
    cursor: Option<Area>,
    regions: Regions,
    marks: Marks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boxed {
    pub(crate) top: usize,
    pub(crate) bottom: usize,
    pub left: usize,
    pub right: usize,
}

const BOX_CHARACTERS: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257F}';

const TITLE_LINE: usize = 1;

const TAB_AND_EDGE: usize = 2;

fn open_tab(tabs: &str, edge: &str, bottom_left: &str) -> Option<String> {
    let edge: Vec<char> = edge.chars().collect();
    let space = ' ';
    let corner = edge.iter().enumerate().position(|(at, character)| {
        bottom_left.starts_with(*character) && at > 0 && edge[at - 1] == space
    })?;
    let start = edge[..corner].iter().rposition(|character| *character != space)?;
    let label: String = tabs.chars().skip(start + 1).take(corner - start - 1).collect();
    Some(label.trim().to_string())
}

fn column_of(line: &str, text: &str) -> Option<usize> {
    let at = line.find(text)?;
    Some(line[..at].chars().count())
}

/// The mark a narrow column draws where it cuts a name short.
const CUT_MARK: char = '…';

/// Whether a line's text at a byte starts a word: the line's start, or after a space or a box character.
fn starts_word(line: &str, at: usize) -> bool {
    line[..at].chars().last().is_none_or(|before| before == ' ' || BOX_CHARACTERS.contains(&before))
}

/// The ways a narrow column may draw a name cut short, the longest first: each start of the name that keeps its
/// first word whole (half of a name of one word), followed by the ellipsis.
fn cuts_of(name: &str) -> Vec<String> {
    let count = name.chars().count();
    let first_word = name.chars().position(|character| character == ' ');
    let shortest = first_word.unwrap_or(count.div_ceil(HALVES));
    let lengths = (shortest..count).rev();
    lengths.map(|length| name.chars().take(length).chain([CUT_MARK]).collect()).collect()
}

/// Whether a text drawn at a byte of a line stands as words of its own.
fn is_whole_word(line: &str, at: usize, text: &str) -> bool {
    starts_word(line, at) && ends_word(line, at + text.len())
}

/// Whether a line's text at a byte ends a word: the line's end, or before a space or a box character.
fn ends_word(line: &str, end: usize) -> bool {
    line[end..].chars().next().is_none_or(|after| after == ' ' || BOX_CHARACTERS.contains(&after))
}

/// The one place of several, or none where there are several or none.
fn only_place(places: &[(usize, usize)]) -> Option<(usize, usize)> {
    match places {
        [only] => Some(*only),
        _ => None,
    }
}

impl Screen {
    pub fn of(program: &impl Screenable) -> Screen {
        let drawn = program.drawn();
        Screen {
            lines: drawn.lines,
            cursor: drawn.cursor,
            regions: drawn.regions,
            marks: program.marks(),
        }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn cursor_area(&self) -> Option<Area> {
        self.cursor
    }

    pub fn shows(&self, text: &str) -> bool {
        self.lines.iter().any(|line| line.contains(text))
    }

    pub fn row_with(&self, text: &str) -> Option<&str> {
        self.lines.iter().find(|line| line.contains(text)).map(String::as_str)
    }

    pub fn place_of(&self, text: &str) -> Option<(usize, usize)> {
        self.lines
            .iter()
            .enumerate()
            .find_map(|(line, drawn)| column_of(drawn, text).map(|column| (line, column)))
    }

    pub fn boxed(&self) -> Option<Boxed> {
        let (top, left) = self.place_of(self.marks.double_top_left)?;
        let right = column_of(&self.lines[top], self.marks.double_top_right)?;
        let below = self.lines[top..]
            .iter()
            .position(|line| column_of(line, self.marks.double_bottom_left) == Some(left))?;
        Some(Boxed { top, bottom: top + below, left, right })
    }

    /// Where a name is drawn, whole, or cut short with an ellipsis as a narrow column draws it: the longest start of
    /// the name followed by the ellipsis, beginning a word and keeping the name's first word whole (half of a name of
    /// one word), so that the start of another name (`env sid a…`) is not taken for it. A cut drawn in more than one
    /// place matches none, since either could be the name.
    pub fn place_of_name(&self, name: &str) -> Option<(usize, usize)> {
        if let Some(place) = self.places_of_whole_words(name).first() {
            return Some(*place);
        }
        let cuts = cuts_of(name);
        let drawn = cuts.iter().map(|cut| self.places_starting_words(cut));
        let places = drawn.into_iter().find(|places| !places.is_empty())?;
        only_place(&places)
    }

    /// Every place where a text is drawn as words of its own, from the top: starting a word and ending one, so that a
    /// name inside a longer word, such as a file's name in the header, is passed over.
    fn places_of_whole_words(&self, text: &str) -> Vec<(usize, usize)> {
        let mut places = Vec::new();
        for (line, drawn) in self.lines.iter().enumerate() {
            let whole = drawn.match_indices(text).filter(|(at, _)| is_whole_word(drawn, *at, text));
            places.extend(whole.map(|(at, _)| (line, drawn[..at].chars().count())));
        }
        places
    }

    /// Every place where a text is drawn at the start of a word: after a space, a box character or the line's start.
    fn places_starting_words(&self, text: &str) -> Vec<(usize, usize)> {
        let mut places = Vec::new();
        for (line, drawn) in self.lines.iter().enumerate() {
            let starts = drawn.match_indices(text).filter(|(at, _)| starts_word(drawn, *at));
            places.extend(starts.map(|(at, _)| (line, drawn[..at].chars().count())));
        }
        places
    }

    pub fn boxes_line_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((line, _))) = (self.boxed(), self.place_of_name(text)) else {
            return false;
        };
        (boxed.top..=boxed.bottom).contains(&line)
    }

    pub fn boxes_column_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((_, column))) = (self.boxed(), self.place_of_name(text)) else {
            return false;
        };
        (boxed.left..=boxed.right).contains(&column)
    }

    pub fn cursor_row(&self) -> Option<&str> {
        let mark = self.marks.cursor.trim();
        // A dialog's cursor is the one keys move, the page's under it standing still.
        self.in_dialog_with(mark).or_else(|| self.row_with(mark))
    }

    pub fn chosen_tab(&self) -> Option<String> {
        let bottom_left = self.marks.bottom_left;
        self.lines.windows(TAB_AND_EDGE).find_map(|pair| open_tab(&pair[0], &pair[1], bottom_left))
    }

    fn at_cursor(&self) -> Option<&str> {
        let row = self.cursor_row()?;
        let (_, after) = row.split_once(self.marks.cursor.trim())?;
        Some(after.trim_start())
    }

    /// Whether the button of a name is the one under the cursor: boxed and double-lined, or on one line in brackets
    /// beside the cursor's mark.
    pub(crate) fn cursor_on_button(&self, name: &str) -> bool {
        let bracketed = named(marks::MSG_STACKED_BUTTON, &[(fill::NAME, name.into())]);
        let in_brackets = self.at_cursor().is_some_and(|after| after.starts_with(&bracketed));
        in_brackets || self.selected_button().as_deref() == Some(name)
    }

    pub fn cursor_on(&self, label: &str) -> bool {
        self.at_cursor().is_some_and(|after| after.starts_with(label))
    }

    fn lines_of(&self, part: Option<Area>) -> &[String] {
        let Some(area) = part else {
            return &[];
        };
        let end = (area.top + area.height).min(self.lines.len());
        self.lines.get(area.top..end).unwrap_or(&[])
    }

    fn inside(line: &str, area: Area) -> String {
        line.chars().skip(area.left).take(area.width).collect()
    }

    fn in_dialog_with(&self, text: &str) -> Option<&str> {
        let area = self.regions.dialog?;
        self.lines_of(Some(area))
            .iter()
            .find(|line| Screen::inside(line, area).contains(text))
            .map(String::as_str)
    }

    pub(crate) fn selected_button(&self) -> Option<String> {
        let line = self.row_with(self.marks.double_bar)?;
        let face = line.split(self.marks.double_bar).nth(1)?;
        Some(face.trim().to_string())
    }

    pub fn header(&self) -> String {
        let lines: Vec<&str> =
            self.lines_of(self.regions.header).iter().map(|line| line.trim()).collect();
        lines.join(' '.to_string().as_str())
    }

    pub fn status(&self) -> String {
        let line = self.lines_of(self.regions.status).first();
        line.map(|line| line.trim().to_string()).unwrap_or_default()
    }
}

/// Goes to the top, where a person starts to look, then down to the first row that shows what is sought, so that the
/// page scrolls as it does for a person reading down to it.
pub(crate) fn can_go_to(program: &mut impl Screenable, shown: &[&str]) -> bool {
    can_go_down_from_top(program, &|screen: &Screen| cursor_shows(screen, shown))
}

/// Goes to the top, then down to the first row that shows a name as words of its own, so that a longer name starting with
/// it is passed over.
pub fn can_go_to_name(program: &mut impl Screenable, name: &str) -> bool {
    can_go_down_from_top(program, &|screen: &Screen| {
        let row = screen.cursor_row().unwrap_or_default();
        row.match_indices(name).any(|(at, _)| is_whole_word(row, at, name))
    })
}

/// Goes to the top, then down until what is drawn holds.
fn can_go_down_from_top(program: &mut impl Screenable, holds: &dyn Fn(&Screen) -> bool) -> bool {
    let at_edge = |_: &Screen| false;
    let (up, down) = (program.arrow_key(Arrow::Up), program.arrow_key(Arrow::Down));
    press_toward(program, up, &at_edge);
    press_toward(program, down, holds)
}

/// Presses a key until what is drawn holds, or until a press changes nothing drawn, which is where the cursor stops at
/// an edge; the screen is drawn once a step.
fn press_toward(program: &mut impl Screenable, key: &str, holds: &dyn Fn(&Screen) -> bool) -> bool {
    let mut screen = Screen::of(program);
    for _ in 0..MAX_PRESSES {
        if holds(&screen) {
            return true;
        }
        program.press_key(key);
        let next = Screen::of(program);
        if next.lines() == screen.lines() {
            return false;
        }
        screen = next;
    }
    holds(&screen)
}

pub fn can_go_right_to(program: &mut impl Screenable, label: &str) -> bool {
    let right = program.arrow_key(Arrow::Right);
    press_until(program, right, &|screen| screen.cursor_on(label))
}

pub fn can_turn_to_tab(program: &mut impl Screenable, key: &str, tab: &str) -> bool {
    press_until(program, key, &|screen| {
        screen.chosen_tab().is_some_and(|label| label.starts_with(tab))
    })
}

pub fn can_go_down_to(program: &mut impl Screenable, label: &str) -> bool {
    let down = program.arrow_key(Arrow::Down);
    press_until(program, down, &|screen| screen.cursor_on(label))
}

/// Goes to the cell where a line and a column meet, as the double-lined box round the cursor's cell shows: from the
/// top left, along each line in turn.
pub fn can_go_to_cell(program: &mut impl Screenable, line_of: &str, column_of: &str) -> bool {
    let (up, down) = (program.arrow_key(Arrow::Up), program.arrow_key(Arrow::Down));
    let (left, right) = (program.arrow_key(Arrow::Left), program.arrow_key(Arrow::Right));
    press_many(program, up);
    for _ in 0..MAX_PRESSES {
        press_many(program, left);
        if press_until(program, right, &|screen| box_on(screen, line_of, column_of)) {
            return true;
        }
        program.press_key(down);
    }
    false
}

fn box_on(screen: &Screen, line_of: &str, column_of: &str) -> bool {
    screen.boxes_line_of(line_of) && screen.boxes_column_of(column_of)
}

fn press_many(program: &mut impl Screenable, key: &str) {
    for _ in 0..MAX_PRESSES {
        program.press_key(key);
    }
}

/// Presses a key until the line the cursor stands on shows a text, such as PgDn from heading to heading.
pub fn can_press_to_line(program: &mut impl Screenable, key: &str, text: &str) -> bool {
    press_until(program, key, &|screen| {
        let line = screen.cursor_area().and_then(|area| screen.lines().get(area.top));
        line.is_some_and(|line| line.contains(text))
    })
}

/// Presses a key until the line the cursor stands on is labeled with a text: the line, its box characters and spaces
/// passed over, starts with the label and then a space, as a grid's row does and a section's heading does not.
pub fn can_press_to_label(program: &mut impl Screenable, key: &str, label: &str) -> bool {
    press_until(program, key, &|screen| screen.cursor_label_is(label))
}

impl Screen {
    /// Whether the line the cursor stands on is labeled with a text, as `can_press_to_label` says.
    pub(crate) fn cursor_label_is(&self, label: &str) -> bool {
        let Some(line) = self.cursor_area().and_then(|area| self.lines().get(area.top)) else {
            return false;
        };
        let start = line.trim_start_matches(|character: char| {
            character == ' ' || BOX_CHARACTERS.contains(&character)
        });
        start.strip_prefix(label).is_some_and(|rest| rest.starts_with(' '))
    }
}

pub fn can_go_down_to_button(program: &mut impl Screenable, name: &str) -> bool {
    let down = program.arrow_key(Arrow::Down);
    press_until(program, down, &|screen| screen.cursor_on_button(name))
}

/// Presses a key until what is drawn holds, drawing the screen once a step.
fn press_until(program: &mut impl Screenable, key: &str, holds: &dyn Fn(&Screen) -> bool) -> bool {
    for _ in 0..MAX_PRESSES {
        if holds(&Screen::of(program)) {
            return true;
        }
        program.press_key(key);
    }
    holds(&Screen::of(program))
}

fn cursor_shows(screen: &Screen, shown: &[&str]) -> bool {
    let row = screen.cursor_row().unwrap_or_default();
    let button = screen.selected_button().unwrap_or_default();
    let on_row = shown.iter().all(|text| row.contains(text));
    on_row || shown.iter().all(|text| button.contains(text))
}

impl Screen {
    pub fn lines_showing(&self, text: &str) -> usize {
        let showing = self.lines.iter().filter(|line| line.contains(text));
        showing.count()
    }

    pub fn mark_after(&self, name: &str) -> String {
        let Some((line, column)) = self.place_of(name) else {
            return String::new();
        };
        let after = self.lines[line].chars().skip(column + name.chars().count());
        let in_cell: String =
            after.take_while(|character| !BOX_CHARACTERS.contains(character)).collect();
        in_cell.trim().to_string()
    }

    pub fn boxed_text(&self) -> String {
        let Some(boxed) = self.boxed() else {
            return String::new();
        };
        let inside = boxed.right - boxed.left - 1;
        let lines: Vec<String> = self.lines[boxed.top + 1..boxed.bottom]
            .iter()
            .map(|line| line.chars().skip(boxed.left + 1).take(inside).collect())
            .collect();
        let words: Vec<&str> =
            lines.iter().map(|line: &String| line.trim()).filter(|line| !line.is_empty()).collect();
        words.join(' '.to_string().as_str())
    }

    /// The value drawn beside a label wherever it stands, the cursor on it or not, such as a fixed field's.
    pub fn value_beside(&self, label: &str) -> Option<String> {
        let line = self.lines.iter().find(|line| line.contains(label))?;
        let start = line.find(label)? + label.len();
        let after = line[start..].trim_start();
        let value = after.split(self.marks.bar).next().unwrap_or_default();
        let shown = value.split(COLUMN_GAP).next().unwrap_or_default();
        Some(shown.trim().to_string())
    }

    /// The screen column where the value of the field under the cursor starts, after its label.
    pub fn value_column_at_cursor(&self, label: &str) -> Option<usize> {
        let row = self.cursor_row()?;
        let value = self.value_at_cursor(label)?;
        let after_label = row.find(label)? + label.len();
        let at = after_label + row[after_label..].find(&value)?;
        Some(row[..at].chars().count())
    }

    pub fn value_at_cursor(&self, label: &str) -> Option<String> {
        let after = self.at_cursor()?.strip_prefix(label)?.trim_start();
        let value = after.split(self.marks.bar).next().unwrap_or_default();
        let gap = COLUMN_GAP;
        Some(value.split(gap).next().unwrap_or_default().trim().to_string())
    }

    pub fn legend(&self) -> Vec<String> {
        self.lines_of(self.regions.legend)
            .iter()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    pub fn has_key(&self, key: &impl LegendKey) -> bool {
        self.has_key_labeled(key, key.what())
    }

    pub fn has_key_labeled(&self, key: &impl LegendKey, what: &str) -> bool {
        let label = named(legends::MSG_LEGEND_LABEL, &[(fill::LABEL, key.label().into())]);
        let what = named(legends::MSG_LEGEND_WHAT, &[(fill::WHAT, what.into())]);
        let drawn = label + what.trim_end();
        self.legend().iter().any(|line| line.contains(drawn.trim()))
    }

    pub fn dialog_shows(&self, text: &str) -> bool {
        self.in_dialog_with(text).is_some()
    }

    pub fn dialog_title(&self) -> Option<String> {
        let area = self.regions.dialog?;
        let line = self.lines_of(Some(area)).get(TITLE_LINE)?;
        let inside = Screen::inside(line, area);
        let title = inside.split(self.marks.heavy_bar).nth(1)?;
        Some(title.trim().to_string())
    }
}

pub(crate) fn can_go_up_to(program: &mut impl Screenable, label: &str) -> bool {
    let up = program.arrow_key(Arrow::Up);
    press_until(program, up, &|screen| screen.cursor_on(label))
}

pub(crate) fn can_go_down_to_line(program: &mut impl Screenable, text: &str) -> bool {
    let down = program.arrow_key(Arrow::Down);
    can_press_to_line(program, down, text)
}

pub(crate) fn can_press_until_visible(
    program: &mut impl Screenable,
    key: &str,
    text: &str,
) -> bool {
    press_until(program, key, &|screen| screen.shows(text))
}

pub(crate) fn can_go_right_to_button(program: &mut impl Screenable, name: &str) -> bool {
    let right = program.arrow_key(Arrow::Right);
    press_until(program, right, &|screen| screen.cursor_on_button(name))
}

/// Press a key until the page offers a key, which only some places do.
pub(crate) fn can_go_until_available(
    program: &mut impl Screenable,
    key: &str,
    wanted: &impl LegendKey,
) -> bool {
    press_until(program, key, &|screen| screen.has_key(wanted))
}

fn assert_reached(program: &impl Screenable, reached: bool, sought: &str) {
    let screen = Screen::of(program);
    assert!(reached, "{sought} is not reached: {:#?}", screen.lines());
}

pub fn press(program: &mut impl Screenable, key: &impl LegendKey) {
    program.press_key(key.first_key());
}

pub fn go_to(program: &mut impl Screenable, shown: &[&str]) {
    let reached = can_go_to(program, shown);
    assert_reached(program, reached, &shown.join(SOUGHT_JOIN));
}

pub fn go_right_to(program: &mut impl Screenable, label: &str) {
    let reached = can_go_right_to(program, label);
    assert_reached(program, reached, label);
}

pub fn go_down_to(program: &mut impl Screenable, label: &str) {
    let reached = can_go_down_to(program, label);
    assert_reached(program, reached, label);
}

pub fn turn_to_tab(program: &mut impl Screenable, key: &str, tab: &str) {
    let reached = can_turn_to_tab(program, key, tab);
    assert_reached(program, reached, tab);
}

pub fn go_to_cell(program: &mut impl Screenable, line_of: &str, column_of: &str) {
    let reached = can_go_to_cell(program, line_of, column_of);
    assert_reached(program, reached, &[line_of, column_of].join(SOUGHT_JOIN));
}

pub fn go_up_to(program: &mut impl Screenable, label: &str) {
    let reached = can_go_up_to(program, label);
    assert_reached(program, reached, label);
}

/// Goes to the last cell of a line of a grid.
pub fn go_to_line_end(program: &mut impl Screenable, line_of: &str) {
    go_to_cell(program, line_of, line_of);
    let right = program.arrow_key(Arrow::Right);
    press_many(program, right);
}

/// Goes down until the button of a name is under the cursor.
pub fn go_down_to_button(program: &mut impl Screenable, name: &str) {
    let reached = can_go_down_to_button(program, name);
    assert_reached(program, reached, name);
}

/// Goes Right until the button of a name is under the cursor.
pub fn go_right_to_button(program: &mut impl Screenable, name: &str) {
    let reached = can_go_right_to_button(program, name);
    assert_reached(program, reached, name);
}

pub fn go_down_to_line(program: &mut impl Screenable, text: &str) {
    let reached = can_go_down_to_line(program, text);
    assert_reached(program, reached, text);
}

pub fn press_until_visible(program: &mut impl Screenable, key: &str, text: &str) {
    let reached = can_press_until_visible(program, key, text);
    assert_reached(program, reached, text);
}

pub fn go_down_until_available(program: &mut impl Screenable, wanted: &impl LegendKey) {
    let down = program.arrow_key(Arrow::Down);
    go_until_available(program, down, wanted);
}

/// Press an arrow until the page offers a key, which only some places do.
pub fn go_until_available(program: &mut impl Screenable, key: &str, wanted: &impl LegendKey) {
    let reached = can_go_until_available(program, key, wanted);
    assert_reached(program, reached, wanted.label());
}
