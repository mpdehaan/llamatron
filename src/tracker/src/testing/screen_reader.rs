// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page tests' one reader of the screen, as a person reads it (.claude/rules/TESTING.md, "A UI test reads the
//! page"): the tracker draws its whole screen, and every question is answered from the lines drawn, never from a page's
//! fields; the cursor is moved as a person moves it, by the arrows, until the drawn `▶` is on the row asked for.

use llamatron_names::{characters, fill, keys};
use llamatron_strings::{legends, named};

use crate::keys::bindings::Binding;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::screen::drawing::{BoxCharacters as Boxes, SELECTED_MARK};
use crate::widgets::geometry::Area;
use crate::widgets::map::Regions;

/// What joins the texts a failed move names.
const SOUGHT_JOIN: &str = ", ";
/// The most presses moving the cursor to a row takes before the row is taken as not on the page.
const MOST_PRESSES: usize = 60;
/// What parts a field's value from the next column's label on a row: a value holds no two spaces together.
const COLUMN_GAP: &str = "  ";

/// A screen as drawn, a line of text for each of its rows, top to bottom, the area its page's widgets drew the
/// cursor on, where one did, and where each part of the screen was drawn.
pub(crate) struct Screen {
    lines: Vec<String>,
    cursor: Option<Area>,
    regions: Regions,
}

/// The double-lined box drawn on a page, such as Arrange's cursor: its top and bottom lines and its left and right
/// columns, in characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Boxed {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

/// The characters boxes and grids are drawn with, which end a cell's text.
const BOX_CHARACTERS: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257F}';

/// The line of a dialog's box its title stands on, under its top edge.
const TITLE_LINE: usize = 1;

/// A row of tabs and the edge under it.
const TAB_AND_EDGE: usize = 2;

/// The label of the tab a row of tabs draws open onto the edge under it: the run of spaces in the edge that ends at a
/// bottom-left corner, under the tab.
fn open_tab(tabs: &str, edge: &str) -> Option<String> {
    let edge: Vec<char> = edge.chars().collect();
    let space = characters::SPACE;
    let corner = edge.iter().enumerate().position(|(at, character)| {
        Boxes::BOTTOM_LEFT.starts_with(*character) && at > 0 && edge[at - 1] == space
    })?;
    let start = edge[..corner]
        .iter()
        .rposition(|character| *character != space)?;
    let label: String = tabs
        .chars()
        .skip(start + 1)
        .take(corner - start - 1)
        .collect();
    Some(label.trim().to_string())
}

/// The column, in characters, where a text first stands on a line.
fn column_of(line: &str, text: &str) -> Option<usize> {
    let at = line.find(text)?;
    Some(line[..at].chars().count())
}

impl Screen {
    /// The tracker's screen at 80x24.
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

    /// Where a page's widget reported drawing the cursor, such as a step grid's or the piano roll's cell, its line
    /// counted from the screen's top; none where no widget reported one or a dialog stands over the page.
    pub(crate) fn cursor_area(&self) -> Option<Area> {
        self.cursor
    }

    /// Whether any line shows a text.
    pub(crate) fn shows(&self, text: &str) -> bool {
        self.lines.iter().any(|line| line.contains(text))
    }

    /// How many lines show a text.
    pub(crate) fn lines_showing(&self, text: &str) -> usize {
        let showing = self.lines.iter().filter(|line| line.contains(text));
        showing.count()
    }

    /// The first line showing a text.
    pub(crate) fn row_with(&self, text: &str) -> Option<&str> {
        self.lines
            .iter()
            .find(|line| line.contains(text))
            .map(String::as_str)
    }

    /// What stands after a name in the cell where the name is first drawn, up to the cell's edge: the mark a track's
    /// heading shows after the track's name, or nothing.
    pub(crate) fn mark_after(&self, name: &str) -> String {
        let Some((line, column)) = self.place_of(name) else {
            return String::new();
        };
        let after = self.lines[line].chars().skip(column + name.chars().count());
        let in_cell: String = after
            .take_while(|character| !BOX_CHARACTERS.contains(character))
            .collect();
        in_cell.trim().to_string()
    }

    /// Where a text first stands: its line, and its column in characters.
    pub(crate) fn place_of(&self, text: &str) -> Option<(usize, usize)> {
        self.lines
            .iter()
            .enumerate()
            .find_map(|(line, drawn)| column_of(drawn, text).map(|column| (line, column)))
    }

    /// The double-lined box drawn on the page, from its top left corner to the bottom left corner under it.
    pub(crate) fn boxed(&self) -> Option<Boxed> {
        let (top, left) = self.place_of(Boxes::DOUBLE_TOP_LEFT)?;
        let right = column_of(&self.lines[top], Boxes::DOUBLE_TOP_RIGHT)?;
        let below = self.lines[top..]
            .iter()
            .position(|line| column_of(line, Boxes::DOUBLE_BOTTOM_LEFT) == Some(left))?;
        Some(Boxed {
            top,
            bottom: top + below,
            left,
            right,
        })
    }

    /// The text inside the double-lined box, each line's trimmed and the lines joined by a space.
    pub(crate) fn boxed_text(&self) -> String {
        let Some(boxed) = self.boxed() else {
            return String::new();
        };
        let inside = boxed.right - boxed.left - 1;
        let lines: Vec<String> = self.lines[boxed.top + 1..boxed.bottom]
            .iter()
            .map(|line| line.chars().skip(boxed.left + 1).take(inside).collect())
            .collect();
        let words: Vec<&str> = lines
            .iter()
            .map(|line: &String| line.trim())
            .filter(|line| !line.is_empty())
            .collect();
        words.join(characters::SPACE.to_string().as_str())
    }

    /// Whether the double-lined box covers the line where a text first stands.
    pub(crate) fn boxes_line_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((line, _))) = (self.boxed(), self.place_of(text)) else {
            return false;
        };
        (boxed.top..=boxed.bottom).contains(&line)
    }

    /// Whether the double-lined box covers the column where a text first stands.
    pub(crate) fn boxes_column_of(&self, text: &str) -> bool {
        let (Some(boxed), Some((_, column))) = (self.boxed(), self.place_of(text)) else {
            return false;
        };
        (boxed.left..=boxed.right).contains(&column)
    }

    /// The line the cursor's `▶` is on.
    pub(crate) fn cursor_row(&self) -> Option<&str> {
        let mark = SELECTED_MARK.trim();
        // A dialog's cursor is the one keys move, the page's under it standing still.
        self.in_dialog_with(mark).or_else(|| self.row_with(mark))
    }

    /// The chosen tab of a tab box, as its label is drawn: the tab whose bottom edge is left open onto the box.
    pub(crate) fn chosen_tab(&self) -> Option<String> {
        self.lines
            .windows(TAB_AND_EDGE)
            .find_map(|pair| open_tab(&pair[0], &pair[1]))
    }

    /// What stands after the cursor's `❯` on its row, so that a row of two columns reads as the field the cursor is on.
    fn at_cursor(&self) -> Option<&str> {
        let row = self.cursor_row()?;
        let (_, after) = row.split_once(SELECTED_MARK.trim())?;
        Some(after.trim_start())
    }

    /// Whether the cursor's `❯` stands on a field with a label.
    pub(crate) fn cursor_on(&self, label: &str) -> bool {
        self.at_cursor()
            .is_some_and(|after| after.starts_with(label))
    }

    /// The value of the field the cursor's `❯` stands on, after its label, up to the next field's gap or the side of a
    /// box; none where the cursor is not on a field with the label.
    pub(crate) fn value_at_cursor(&self, label: &str) -> Option<String> {
        let after = self.at_cursor()?.strip_prefix(label)?.trim_start();
        let value = after.split(Boxes::BAR).next().unwrap_or_default();
        let gap = COLUMN_GAP;
        Some(
            value
                .split(gap)
                .next()
                .unwrap_or_default()
                .trim()
                .to_string(),
        )
    }

    /// The lines a part of the screen was drawn on, where it was drawn.
    fn lines_of(&self, part: Option<Area>) -> &[String] {
        let Some(area) = part else {
            return &[];
        };
        let end = (area.top + area.size.height).min(self.lines.len());
        self.lines.get(area.top..end).unwrap_or(&[])
    }

    /// What a line shows between the sides of an area.
    fn inside(line: &str, area: Area) -> String {
        line.chars().skip(area.left).take(area.size.width).collect()
    }

    /// The first line of the dialog drawn over the page that shows a text between the dialog's sides.
    fn in_dialog_with(&self, text: &str) -> Option<&str> {
        let area = self.regions.dialog?;
        self.lines_of(Some(area))
            .iter()
            .find(|line| Screen::inside(line, area).contains(text))
            .map(String::as_str)
    }

    /// The face of the button drawn selected, in its double-lined box.
    pub(crate) fn selected_button(&self) -> Option<String> {
        let line = self.row_with(Boxes::DOUBLE_BAR)?;
        let face = line.split(Boxes::DOUBLE_BAR).nth(1)?;
        Some(face.trim().to_string())
    }

    /// The title of the dialog drawn over the page: the first line inside its box, between its sides.
    pub(crate) fn dialog_title(&self) -> Option<String> {
        let area = self.regions.dialog?;
        let line = self.lines_of(Some(area)).get(TITLE_LINE)?;
        let inside = Screen::inside(line, area);
        let title = inside.split(Boxes::HEAVY_BAR).nth(1)?;
        Some(title.trim().to_string())
    }

    /// The legend: the lines the page drew its legend on.
    pub(crate) fn legend(&self) -> Vec<String> {
        self.lines_of(self.regions.legend)
            .iter()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// Whether the legend offers a binding: its key's label and what it does, as the legend draws them.
    pub(crate) fn has_key(&self, binding: &Binding) -> bool {
        self.has_key_labeled(binding, binding.what)
    }

    /// Whether the legend offers a binding's key as doing what a word says, where the place the cursor is on gives the
    /// key a word of its own, as ENTER on a Name reads rename.
    pub(crate) fn has_key_labeled(&self, binding: &Binding, what: &str) -> bool {
        let label = named(
            legends::MSG_LEGEND_LABEL,
            &[(fill::LABEL, binding.name.into())],
        );
        let what = named(legends::MSG_LEGEND_WHAT, &[(fill::WHAT, what.into())]);
        let drawn = label + what.trim_end();
        self.legend().iter().any(|line| line.contains(drawn.trim()))
    }

    /// The header as the page drew it, its crumbs among its text, the lines joined by a space.
    pub(crate) fn header(&self) -> String {
        let lines: Vec<&str> = self
            .lines_of(self.regions.header)
            .iter()
            .map(|line| line.trim())
            .collect();
        lines.join(characters::SPACE.to_string().as_str())
    }

    /// The status line, as the page drew it.
    pub(crate) fn status(&self) -> String {
        let line = self.lines_of(self.regions.status).first();
        line.map(|line| line.trim().to_string()).unwrap_or_default()
    }
}

/// Move the cursor as a person does, Up to the top and then Down, until the drawn row holding the cursor, or the button
/// drawn selected, shows each of some texts; whether it got there.
fn can_go_to(tracker: &mut Tracker, shown: &[&str]) -> bool {
    for _ in 0..MOST_PRESSES {
        tracker.press(keys::UP);
    }
    for _ in 0..MOST_PRESSES {
        if cursor_shows(tracker, shown) {
            return true;
        }
        tracker.press(keys::DOWN);
    }
    cursor_shows(tracker, shown)
}

/// Move the cursor Right, as a person goes to the column beside in a tab box, until its `❯` stands on the field with a
/// label; whether it got there.
fn can_go_right_to(tracker: &mut Tracker, label: &str) -> bool {
    press_until(tracker, keys::RIGHT, &|tracker| {
        Screen::of(tracker).cursor_on(label)
    })
}

/// Press a key, as a person turns a tab box's tabs with PgDn, until the chosen tab's label starts with a text; whether it
/// came to.
fn can_turn_to_tab(tracker: &mut Tracker, key: &str, tab: &str) -> bool {
    press_until(tracker, key, &|tracker| {
        let chosen = Screen::of(tracker).chosen_tab();
        chosen.is_some_and(|label| label.starts_with(tab))
    })
}

/// Move the cursor Down, as a person goes on down a column whose box scrolls, until its `❯` stands on the field with a
/// label; whether it got there.
fn can_go_down_to(tracker: &mut Tracker, label: &str) -> bool {
    press_until(tracker, keys::DOWN, &|tracker| {
        Screen::of(tracker).cursor_on(label)
    })
}

/// Move a page's double-lined box as a person moves Arrange's cursor, until it covers the line where one text stands and
/// the column where another stands, such as a scene's name and a track's heading: from the top, each row swept from
/// its left edge rightwards, which scrolls what is off to the right into sight; whether it got there.
fn can_go_to_cell(tracker: &mut Tracker, line_of: &str, column_of: &str) -> bool {
    press_many(tracker, keys::UP);
    for _ in 0..MOST_PRESSES {
        press_many(tracker, keys::LEFT);
        if press_until(tracker, keys::RIGHT, &|tracker| {
            box_on(tracker, line_of, column_of)
        }) {
            return true;
        }
        tracker.press(keys::DOWN);
    }
    false
}

/// Whether the double-lined box covers the line where one text stands and the column where another stands.
fn box_on(tracker: &Tracker, line_of: &str, column_of: &str) -> bool {
    let screen = Screen::of(tracker);
    screen.boxes_line_of(line_of) && screen.boxes_column_of(column_of)
}

/// Press a key as many times as a cursor could need to reach an edge.
fn press_many(tracker: &mut Tracker, key: &str) {
    for _ in 0..MOST_PRESSES {
        tracker.press(key);
    }
}

/// Move the cursor Down a grid, as a person goes down the pattern editor's rows, until the line the grid reports its
/// cursor on shows a text, such as a row's label; whether it got there.
fn can_go_down_to_line(tracker: &mut Tracker, text: &str) -> bool {
    press_until(tracker, keys::DOWN, &|tracker| {
        let screen = Screen::of(tracker);
        let line = screen
            .cursor_area()
            .and_then(|area| screen.lines().get(area.top));
        line.is_some_and(|line| line.contains(text))
    })
}

/// Press a key until a text is drawn, as a person turns to the tab that holds a field; whether it came into sight.
fn reaches_visible(tracker: &mut Tracker, key: &str, text: &str) -> bool {
    press_until(tracker, key, &|tracker| Screen::of(tracker).shows(text))
}

/// Press a key until something holds of the screen, at most MOST_PRESSES times; whether it came to hold.
fn press_until(tracker: &mut Tracker, key: &str, holds: &dyn Fn(&Tracker) -> bool) -> bool {
    for _ in 0..MOST_PRESSES {
        if holds(tracker) {
            return true;
        }
        tracker.press(key);
    }
    holds(tracker)
}

/// Move the cursor Down until the legend offers a binding, as a person moves on until the key they want shows; whether
/// it came to.
fn can_go_down_until_available(tracker: &mut Tracker, binding: &Binding) -> bool {
    for _ in 0..MOST_PRESSES {
        if Screen::of(tracker).has_key(binding) {
            return true;
        }
        tracker.press(keys::DOWN);
    }
    Screen::of(tracker).has_key(binding)
}

/// Whether the drawn row holding the cursor, or the button drawn selected, shows each of some texts.
fn cursor_shows(tracker: &Tracker, shown: &[&str]) -> bool {
    let screen = Screen::of(tracker);
    let row = screen.cursor_row().unwrap_or_default();
    let button = screen.selected_button().unwrap_or_default();
    let on_row = shown.iter().all(|text| row.contains(text));
    on_row || shown.iter().all(|text| button.contains(text))
}

/// Fail, with what was sought and the screen as drawn, where a person could not get there.
fn must(tracker: &Tracker, reached: bool, sought: &str) {
    let screen = Screen::of(tracker);
    assert!(reached, "{sought} is not reached: {:#?}", screen.lines());
}

/// Press the key a binding binds, as a person presses the key the legend shows.
pub(crate) fn press(tracker: &mut Tracker, binding: &Binding) {
    tracker.press(first_key(binding));
}

/// Go to the row, or the button, that shows each of some texts, with Up and Down.
pub(crate) fn go_to(tracker: &mut Tracker, shown: &[&str]) {
    let reached = can_go_to(tracker, shown);
    must(tracker, reached, &shown.join(SOUGHT_JOIN));
}

/// Go Right to the field with a label, as to the column beside in a tab box.
pub(crate) fn go_right_to(tracker: &mut Tracker, label: &str) {
    let reached = can_go_right_to(tracker, label);
    must(tracker, reached, label);
}

/// Go Down to the field with a label, as down a column whose box scrolls.
pub(crate) fn go_down_to(tracker: &mut Tracker, label: &str) {
    let reached = can_go_down_to(tracker, label);
    must(tracker, reached, label);
}

/// Turn a tab box's tabs with a key until the chosen tab's label starts with a text.
pub(crate) fn turn_to_tab(tracker: &mut Tracker, key: &str, tab: &str) {
    let reached = can_turn_to_tab(tracker, key, tab);
    must(tracker, reached, tab);
}

/// Move a page's double-lined box, as Arrange's cursor, onto the line where one text stands and the column where
/// another stands, such as a scene's name and a track's heading.
pub(crate) fn go_to_cell(tracker: &mut Tracker, line_of: &str, column_of: &str) {
    let reached = can_go_to_cell(tracker, line_of, column_of);
    must(tracker, reached, &[line_of, column_of].join(SOUGHT_JOIN));
}

/// Go Down a grid, as down the pattern editor's rows, to the line that shows a text, such as a row's label.
pub(crate) fn go_down_to_line(tracker: &mut Tracker, text: &str) {
    let reached = can_go_down_to_line(tracker, text);
    must(tracker, reached, text);
}

/// Press a key until a text is drawn, as a person turns to the tab that holds a field.
pub(crate) fn press_until_visible(tracker: &mut Tracker, key: &str, text: &str) {
    let reached = reaches_visible(tracker, key, text);
    must(tracker, reached, text);
}

/// Go Down until the legend offers a binding, as a person moves on until the key they want shows.
pub(crate) fn go_down_until_available(tracker: &mut Tracker, binding: &Binding) {
    let reached = can_go_down_until_available(tracker, binding);
    must(tracker, reached, binding.name);
}
