// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page tests' one reader of the screen, as a person reads it (.claude/rules/TESTING.md, "A UI test reads the
//! page"): the tracker draws its whole screen, and every question is answered from the lines drawn, never from a page's
//! fields; the cursor is moved as a person moves it, by the arrows, until the drawn `▶` is on the row asked for.

use llamatron_names::{fill, keys};
use llamatron_strings::{legends, named};

use crate::app::{Tracker, SMALL_HEIGHT, SMALL_WIDTH};
use crate::drawing::{BoxCharacters as Boxes, SELECTED_MARK};
use crate::tables::keybindings::Binding;

/// The most presses moving the cursor to a row takes before the row is taken as not on the page.
const MOST_PRESSES: usize = 60;

/// A screen as drawn, a line of text for each of its rows, top to bottom.
pub(crate) struct Screen {
    lines: Vec<String>,
}

impl Screen {
    /// The tracker's screen at 80x24.
    pub(crate) fn of(tracker: &Tracker) -> Screen {
        Screen::at(tracker, SMALL_WIDTH, SMALL_HEIGHT)
    }

    /// The tracker's screen at a size.
    pub(crate) fn at(tracker: &Tracker, width: usize, height: usize) -> Screen {
        let drawn = tracker.screen(width, height);
        Screen {
            lines: drawn.iter().map(|line| line.text()).collect(),
        }
    }

    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Whether any line shows a text.
    pub(crate) fn shows(&self, text: &str) -> bool {
        self.lines.iter().any(|line| line.contains(text))
    }

    /// The first line showing a text.
    pub(crate) fn row_with(&self, text: &str) -> Option<&str> {
        self.lines
            .iter()
            .find(|line| line.contains(text))
            .map(String::as_str)
    }

    /// The line the cursor's `▶` is on.
    pub(crate) fn cursor_row(&self) -> Option<&str> {
        self.row_with(SELECTED_MARK.trim())
    }

    /// The face of the button drawn selected, in its double-lined box.
    pub(crate) fn selected_button(&self) -> Option<String> {
        let line = self.row_with(Boxes::DOUBLE_BAR)?;
        let face = line.split(Boxes::DOUBLE_BAR).nth(1)?;
        Some(face.trim().to_string())
    }

    /// The title of the dialog drawn over the page: the first line inside its heavy box.
    pub(crate) fn dialog_title(&self) -> Option<String> {
        let top = self
            .lines
            .iter()
            .position(|line| line.contains(Boxes::HEAVY_TOP_LEFT))?;
        let line = self.lines.get(top + 1)?;
        let inside = line.split(Boxes::HEAVY_BAR).nth(1)?;
        Some(inside.trim().to_string())
    }

    /// The legend: the lines under the screen's last rule across its width.
    pub(crate) fn legend(&self) -> Vec<String> {
        let Some(rule) = self.last_rule() else {
            return Vec::new();
        };
        let below = &self.lines[rule + 1..];
        below
            .iter()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// Whether the legend offers a binding: its key's label and what it does, as the legend draws them.
    pub(crate) fn offers(&self, binding: &Binding) -> bool {
        let label = named(
            legends::MSG_LEGEND_LABEL,
            &[(fill::LABEL, binding.name.into())],
        );
        let what = named(
            legends::MSG_LEGEND_WHAT,
            &[(fill::WHAT, binding.what.into())],
        );
        let drawn = label + what.trim_end();
        self.legend().iter().any(|line| line.contains(drawn.trim()))
    }

    /// The status line: the line just above the legend's rule.
    pub(crate) fn status(&self) -> String {
        let Some(rule) = self.last_rule().filter(|rule| *rule > 0) else {
            return String::new();
        };
        self.lines[rule - 1].trim().to_string()
    }

    /// The place of the last line drawn as a rule and nothing else.
    fn last_rule(&self) -> Option<usize> {
        self.lines.iter().rposition(|line| {
            let line = line.trim();
            !line.is_empty()
                && line
                    .chars()
                    .all(|character| Boxes::RULE.starts_with(character))
        })
    }
}

/// Move the cursor as a person does, Up to the top and then Down, until the drawn row holding the cursor, or the button
/// drawn selected, shows each of some texts; whether it got there.
pub(crate) fn move_cursor_to(tracker: &mut Tracker, shown: &[&str]) -> bool {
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

/// Move the cursor Down until the legend offers a binding, as a person moves on until the key they want shows; whether
/// it came to.
pub(crate) fn move_down_until_offered(tracker: &mut Tracker, binding: &Binding) -> bool {
    for _ in 0..MOST_PRESSES {
        if Screen::of(tracker).offers(binding) {
            return true;
        }
        tracker.press(keys::DOWN);
    }
    Screen::of(tracker).offers(binding)
}

/// Whether the drawn row holding the cursor, or the button drawn selected, shows each of some texts.
fn cursor_shows(tracker: &Tracker, shown: &[&str]) -> bool {
    let screen = Screen::of(tracker);
    let row = screen.cursor_row().unwrap_or_default();
    let button = screen.selected_button().unwrap_or_default();
    let on_row = shown.iter().all(|text| row.contains(text));
    on_row || shown.iter().all(|text| button.contains(text))
}
