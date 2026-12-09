// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the drawn screen and presses keys for tests, as a person would.

use llamatron_strings::legends;

use crate::keys::bindings::Binding;
use crate::keys::constants::keys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::screen::drawing::{BoxCharacters as Boxes, SELECTED_MARK};
use crate::widgets::geometry::Area;
use crate::widgets::map::Regions;

const SOUGHT_JOIN: &str = ", ";
const MAX_PRESSES: usize = 60;
const COLUMN_GAP: &str = "  ";

pub(crate) struct Screen {
    lines: Vec<String>,
    cursor: Option<Area>,
    regions: Regions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Boxed {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

const BOX_CHARACTERS: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257F}';

const TITLE_LINE: usize = 1;

const TAB_AND_EDGE: usize = 2;

fn open_tab(tabs: &str, edge: &str) -> Option<String> {
    let edge: Vec<char> = edge.chars().collect();
    let space = ' ';
    let corner = edge.iter().enumerate().position(|(at, character)| {
        Boxes::BOTTOM_LEFT.starts_with(*character) && at > 0 && edge[at - 1] == space
    })?;
    let start = edge[..corner].iter().rposition(|character| *character != space)?;
    let label: String = tabs.chars().skip(start + 1).take(corner - start - 1).collect();
    Some(label.trim().to_string())
}

fn column_of(line: &str, text: &str) -> Option<usize> {
    let at = line.find(text)?;
    Some(line[..at].chars().count())
}

impl Screen {
    pub(crate) fn of(tracker: &Tracker) -> Screen {
        let drawn = tracker.screen_drawn();
        Screen {
            lines: drawn.lines.iter().map(|line| line.text()).collect(),
            cursor: drawn.map.cursor(),
            regions: drawn.map.regions,
        }
    }

    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    pub(crate) fn cursor_area(&self) -> Option<Area> {
        self.cursor
    }

    pub(crate) fn shows(&self, text: &str) -> bool {
        self.lines.iter().any(|line| line.contains(text))
    }

    pub(crate) fn lines_showing(&self, text: &str) -> usize {
        let showing = self.lines.iter().filter(|line| line.contains(text));
        showing.count()
    }

    pub(crate) fn row_with(&self, text: &str) -> Option<&str> {
        self.lines.iter().find(|line| line.contains(text)).map(String::as_str)
    }

    pub(crate) fn mark_after(&self, name: &str) -> String {
        let Some((line, column)) = self.place_of(name) else {
            return String::new();
        };
        let after = self.lines[line].chars().skip(column + name.chars().count());
        let in_cell: String =
            after.take_while(|character| !BOX_CHARACTERS.contains(character)).collect();
        in_cell.trim().to_string()
    }

    pub(crate) fn place_of(&self, text: &str) -> Option<(usize, usize)> {
        self.lines
            .iter()
            .enumerate()
            .find_map(|(line, drawn)| column_of(drawn, text).map(|column| (line, column)))
    }

    pub(crate) fn boxed(&self) -> Option<Boxed> {
        let (top, left) = self.place_of(Boxes::DOUBLE_TOP_LEFT)?;
        let right = column_of(&self.lines[top], Boxes::DOUBLE_TOP_RIGHT)?;
        let below = self.lines[top..]
            .iter()
            .position(|line| column_of(line, Boxes::DOUBLE_BOTTOM_LEFT) == Some(left))?;
        Some(Boxed { top, bottom: top + below, left, right })
    }

    pub(crate) fn boxed_text(&self) -> String {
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

    pub(crate) fn boxes_line_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((line, _))) = (self.boxed(), self.place_of(text)) else {
            return false;
        };
        (boxed.top..=boxed.bottom).contains(&line)
    }

    pub(crate) fn boxes_column_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((_, column))) = (self.boxed(), self.place_of(text)) else {
            return false;
        };
        (boxed.left..=boxed.right).contains(&column)
    }

    pub(crate) fn cursor_row(&self) -> Option<&str> {
        let mark = SELECTED_MARK.trim();
        // A dialog's cursor is the one keys move, the page's under it standing still.
        self.in_dialog_with(mark).or_else(|| self.row_with(mark))
    }

    pub(crate) fn chosen_tab(&self) -> Option<String> {
        self.lines.windows(TAB_AND_EDGE).find_map(|pair| open_tab(&pair[0], &pair[1]))
    }

    fn at_cursor(&self) -> Option<&str> {
        let row = self.cursor_row()?;
        let (_, after) = row.split_once(SELECTED_MARK.trim())?;
        Some(after.trim_start())
    }

    /// Whether the button of a name is the one under the cursor: boxed and double-lined, or on one line in brackets
    /// beside the cursor's mark.
    pub(crate) fn cursor_on_button(&self, name: &str) -> bool {
        let bracketed = named(marks::MSG_STACKED_BUTTON, &[(fill::NAME, name.into())]);
        let in_brackets = self.at_cursor().is_some_and(|after| after.starts_with(&bracketed));
        in_brackets || self.selected_button().as_deref() == Some(name)
    }

    pub(crate) fn cursor_on(&self, label: &str) -> bool {
        self.at_cursor().is_some_and(|after| after.starts_with(label))
    }

    pub(crate) fn value_at_cursor(&self, label: &str) -> Option<String> {
        let after = self.at_cursor()?.strip_prefix(label)?.trim_start();
        let value = after.split(Boxes::BAR).next().unwrap_or_default();
        let gap = COLUMN_GAP;
        Some(value.split(gap).next().unwrap_or_default().trim().to_string())
    }

    /// The value drawn beside a label wherever it stands, the cursor on it or not, such as a fixed field's.
    pub(crate) fn value_beside(&self, label: &str) -> Option<String> {
        let line = self.lines.iter().find(|line| line.contains(label))?;
        let start = line.find(label)? + label.len();
        let after = line[start..].trim_start();
        let value = after.split(Boxes::BAR).next().unwrap_or_default();
        let shown = value.split(COLUMN_GAP).next().unwrap_or_default();
        Some(shown.trim().to_string())
    }

    /// The screen column where the value of the field under the cursor starts, after its label.
    pub(crate) fn value_column_at_cursor(&self, label: &str) -> Option<usize> {
        let row = self.cursor_row()?;
        let value = self.value_at_cursor(label)?;
        let after_label = row.find(label)? + label.len();
        let at = after_label + row[after_label..].find(&value)?;
        Some(row[..at].chars().count())
    }

    fn lines_of(&self, part: Option<Area>) -> &[String] {
        let Some(area) = part else {
            return &[];
        };
        let end = (area.top + area.size.height).min(self.lines.len());
        self.lines.get(area.top..end).unwrap_or(&[])
    }

    fn inside(line: &str, area: Area) -> String {
        line.chars().skip(area.left).take(area.size.width).collect()
    }

    pub(crate) fn dialog_shows(&self, text: &str) -> bool {
        self.in_dialog_with(text).is_some()
    }

    fn in_dialog_with(&self, text: &str) -> Option<&str> {
        let area = self.regions.dialog?;
        self.lines_of(Some(area))
            .iter()
            .find(|line| Screen::inside(line, area).contains(text))
            .map(String::as_str)
    }

    pub(crate) fn selected_button(&self) -> Option<String> {
        let line = self.row_with(Boxes::DOUBLE_BAR)?;
        let face = line.split(Boxes::DOUBLE_BAR).nth(1)?;
        Some(face.trim().to_string())
    }

    pub(crate) fn dialog_title(&self) -> Option<String> {
        let area = self.regions.dialog?;
        let line = self.lines_of(Some(area)).get(TITLE_LINE)?;
        let inside = Screen::inside(line, area);
        let title = inside.split(Boxes::HEAVY_BAR).nth(1)?;
        Some(title.trim().to_string())
    }

    pub(crate) fn legend(&self) -> Vec<String> {
        self.lines_of(self.regions.legend)
            .iter()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    pub(crate) fn has_key(&self, binding: &Binding) -> bool {
        self.has_key_labeled(binding, binding.what)
    }

    pub(crate) fn has_key_labeled(&self, binding: &Binding, what: &str) -> bool {
        let label = named(legends::MSG_LEGEND_LABEL, &[(fill::LABEL, binding.name.into())]);
        let what = named(legends::MSG_LEGEND_WHAT, &[(fill::WHAT, what.into())]);
        let drawn = label + what.trim_end();
        self.legend().iter().any(|line| line.contains(drawn.trim()))
    }

    pub(crate) fn header(&self) -> String {
        let lines: Vec<&str> =
            self.lines_of(self.regions.header).iter().map(|line| line.trim()).collect();
        lines.join(' '.to_string().as_str())
    }

    pub(crate) fn status(&self) -> String {
        let line = self.lines_of(self.regions.status).first();
        line.map(|line| line.trim().to_string()).unwrap_or_default()
    }
}

/// Goes to the top, where a person starts to look, then down to the first row that shows what is sought, so that the
/// page scrolls as it does for a person reading down to it.
fn can_go_to(tracker: &mut Tracker, shown: &[&str]) -> bool {
    let at_edge = |_: &Screen| false;
    press_toward(tracker, keys::UP, &at_edge);
    press_toward(tracker, keys::DOWN, &|screen: &Screen| cursor_shows(screen, shown))
}

/// Presses a key until what is drawn holds, or until a press changes nothing drawn, which is where the cursor stops at
/// an edge; the screen is drawn once a step.
fn press_toward(tracker: &mut Tracker, key: &str, holds: &dyn Fn(&Screen) -> bool) -> bool {
    let mut screen = Screen::of(tracker);
    for _ in 0..MAX_PRESSES {
        if holds(&screen) {
            return true;
        }
        tracker.press(key);
        let next = Screen::of(tracker);
        if next.lines() == screen.lines() {
            return false;
        }
        screen = next;
    }
    holds(&screen)
}

fn can_go_right_to(tracker: &mut Tracker, label: &str) -> bool {
    press_until(tracker, keys::RIGHT, &|tracker| Screen::of(tracker).cursor_on(label))
}

fn can_turn_to_tab(tracker: &mut Tracker, key: &str, tab: &str) -> bool {
    press_until(tracker, key, &|tracker| {
        let chosen = Screen::of(tracker).chosen_tab();
        chosen.is_some_and(|label| label.starts_with(tab))
    })
}

fn can_go_down_to(tracker: &mut Tracker, label: &str) -> bool {
    press_until(tracker, keys::DOWN, &|tracker| Screen::of(tracker).cursor_on(label))
}

fn can_go_to_cell(tracker: &mut Tracker, line_of: &str, column_of: &str) -> bool {
    press_many(tracker, keys::UP);
    for _ in 0..MAX_PRESSES {
        press_many(tracker, keys::LEFT);
        if press_until(tracker, keys::RIGHT, &|tracker| box_on(tracker, line_of, column_of)) {
            return true;
        }
        tracker.press(keys::DOWN);
    }
    false
}

fn box_on(tracker: &Tracker, line_of: &str, column_of: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.boxes_line_of(line_of) && screen.boxes_column_of(column_of)
}

fn press_many(tracker: &mut Tracker, key: &str) {
    for _ in 0..MAX_PRESSES {
        tracker.press(key);
    }
}

fn can_go_down_to_line(tracker: &mut Tracker, text: &str) -> bool {
    press_until(tracker, keys::DOWN, &|tracker| {
        let screen = Screen::of(tracker);
        let line = screen.cursor_area().and_then(|area| screen.lines().get(area.top));
        line.is_some_and(|line| line.contains(text))
    })
}

fn reaches_visible(tracker: &mut Tracker, key: &str, text: &str) -> bool {
    press_until(tracker, key, &|tracker| Screen::of(tracker).shows(text))
}

fn press_until(tracker: &mut Tracker, key: &str, holds: &dyn Fn(&Tracker) -> bool) -> bool {
    for _ in 0..MAX_PRESSES {
        if holds(tracker) {
            return true;
        }
        tracker.press(key);
    }
    holds(tracker)
}

fn can_go_until_available(tracker: &mut Tracker, key: &str, binding: &Binding) -> bool {
    for _ in 0..MAX_PRESSES {
        if Screen::of(tracker).has_key(binding) {
            return true;
        }
        tracker.press(key);
    }
    Screen::of(tracker).has_key(binding)
}

fn cursor_shows(screen: &Screen, shown: &[&str]) -> bool {
    let row = screen.cursor_row().unwrap_or_default();
    let button = screen.selected_button().unwrap_or_default();
    let on_row = shown.iter().all(|text| row.contains(text));
    on_row || shown.iter().all(|text| button.contains(text))
}

fn assert_reached(tracker: &Tracker, reached: bool, sought: &str) {
    let screen = Screen::of(tracker);
    assert!(reached, "{sought} is not reached: {:#?}", screen.lines());
}

pub(crate) fn press(tracker: &mut Tracker, binding: &Binding) {
    tracker.press(first_key(binding));
}

pub(crate) fn go_to(tracker: &mut Tracker, shown: &[&str]) {
    let reached = can_go_to(tracker, shown);
    assert_reached(tracker, reached, &shown.join(SOUGHT_JOIN));
}

pub(crate) fn go_right_to(tracker: &mut Tracker, label: &str) {
    let reached = can_go_right_to(tracker, label);
    assert_reached(tracker, reached, label);
}

pub(crate) fn go_down_to(tracker: &mut Tracker, label: &str) {
    let reached = can_go_down_to(tracker, label);
    assert_reached(tracker, reached, label);
}

pub(crate) fn turn_to_tab(tracker: &mut Tracker, key: &str, tab: &str) {
    let reached = can_turn_to_tab(tracker, key, tab);
    assert_reached(tracker, reached, tab);
}

pub(crate) fn go_to_cell(tracker: &mut Tracker, line_of: &str, column_of: &str) {
    let reached = can_go_to_cell(tracker, line_of, column_of);
    assert_reached(tracker, reached, &[line_of, column_of].join(SOUGHT_JOIN));
}

pub(crate) fn go_up_to(tracker: &mut Tracker, label: &str) {
    let reached = press_until(tracker, keys::UP, &|tracker| Screen::of(tracker).cursor_on(label));
    assert_reached(tracker, reached, label);
}

/// Goes to the last cell of a line of a grid.
pub(crate) fn go_to_line_end(tracker: &mut Tracker, line_of: &str) {
    go_to_cell(tracker, line_of, line_of);
    press_many(tracker, keys::RIGHT);
}

/// Goes down until the button of a name is under the cursor.
pub(crate) fn go_down_to_button(tracker: &mut Tracker, name: &str) {
    let reached =
        press_until(tracker, keys::DOWN, &|tracker| Screen::of(tracker).cursor_on_button(name));
    assert_reached(tracker, reached, name);
}

/// Goes Right until the button of a name is under the cursor.
pub(crate) fn go_right_to_button(tracker: &mut Tracker, name: &str) {
    let reached =
        press_until(tracker, keys::RIGHT, &|tracker| Screen::of(tracker).cursor_on_button(name));
    assert_reached(tracker, reached, name);
}

pub(crate) fn go_down_to_line(tracker: &mut Tracker, text: &str) {
    let reached = can_go_down_to_line(tracker, text);
    assert_reached(tracker, reached, text);
}

pub(crate) fn press_until_visible(tracker: &mut Tracker, key: &str, text: &str) {
    let reached = reaches_visible(tracker, key, text);
    assert_reached(tracker, reached, text);
}

pub(crate) fn go_down_until_available(tracker: &mut Tracker, binding: &Binding) {
    go_until_available(tracker, keys::DOWN, binding);
}

/// Press an arrow until the page offers a key, which only some places do.
pub(crate) fn go_until_available(tracker: &mut Tracker, key: &str, binding: &Binding) {
    let reached = can_go_until_available(tracker, key, binding);
    assert_reached(tracker, reached, binding.name);
}
