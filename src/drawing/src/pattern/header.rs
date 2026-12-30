// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lays out the line over a pattern's drawing: what is on screen at its right, where some of the steps, a kit's voices
//! or the settings under a roll are hidden.

use llamatron_strings::{fill, marks, named};

use crate::text::{cell_width, Text};
use crate::viewport::ScrollingList;
use crate::SPACE;

/// The steps on screen of a count, from the first to before the last, where some are hidden; else nothing.
pub fn steps_shown_text(count: usize, first: usize, last: usize) -> String {
    if last - first >= count {
        return String::new();
    }
    let before = if first > 0 { marks::MSG_MORE_BEFORE } else { "" };
    let after = if last < count { marks::MSG_MORE_AFTER } else { "" };
    named(
        marks::MSG_STEPS_SHOWN,
        &[
            (fill::BEFORE, before.into()),
            (fill::FIRST, (first + 1).into()),
            (fill::LAST, last.into()),
            (fill::AFTER, after.into()),
        ],
    )
}

/// A kit's voices on screen, numbered from the bottom of the grid, where some are hidden; else nothing.
pub fn voices_shown_text(window: &ScrollingList) -> String {
    let visible = window.visible_items();
    let numbers = (window.item_count - visible.end + 1, window.item_count - visible.start);
    rows_shown_text(window, marks::MSG_VOICES_SHOWN, numbers)
}

/// The settings on screen of the box under a roll, numbered from its top, where some are hidden; else nothing.
pub fn settings_shown_text(window: &ScrollingList) -> String {
    let visible = window.visible_items();
    rows_shown_text(window, marks::MSG_SETTINGS_SHOWN, (visible.start + 1, visible.end))
}

/// The rows on screen in a message's words, from the lowest of their numbers to the highest, with a mark on each side
/// where more are hidden; nothing where all are on screen.
fn rows_shown_text(window: &ScrollingList, message: &str, (first, last): (usize, usize)) -> String {
    let visible = window.visible_items();
    if visible.len() == window.item_count {
        return String::new();
    }
    let before = if visible.start > 0 { marks::MSG_MORE_ABOVE } else { "" };
    let after = if visible.end < window.item_count { marks::MSG_MORE_BELOW } else { "" };
    let words = [
        (fill::BEFORE, before.into()),
        (fill::FIRST, first.into()),
        (fill::LAST, last.into()),
        (fill::AFTER, after.into()),
    ];
    named(message, &words)
}

/// The line over a pattern's drawing across a width: what is on screen of what is partly hidden, at its right end;
/// blank where nothing is hidden, so that the drawing under it never moves.
pub fn places_line(places: &[String], width: usize) -> Text {
    let hidden: Vec<&str> =
        places.iter().filter(|place| !place.is_empty()).map(String::as_str).collect();
    if hidden.is_empty() {
        return Text::default();
    }
    let shown = hidden.join(marks::MSG_PLACES_GAP);
    let indent = width.saturating_sub(cell_width(&shown));
    Text::plain(&format!("{}{shown}", SPACE.repeat(indent)))
}
