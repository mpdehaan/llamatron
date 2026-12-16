// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lays out the lines of settings above a pattern's grid, their cells in columns, ending in what is on screen where some
//! of the steps or a kit's voices are hidden.

use std::collections::BTreeMap;

use llamatron_model::pages::pattern_header::PatternHeaderCells;
use llamatron_strings::{fill, marks, named};

use crate::fit;
use crate::text::{cell_width, Text};
use crate::viewport::ScrollingList;

/// Lines of cells, each cell but the last padded to its column's widest, after the header's indent.
fn header_cells(lines: &[Vec<String>]) -> Vec<String> {
    let mut widths: BTreeMap<usize, usize> = BTreeMap::new();
    for cells in lines {
        for (column, cell) in cells[..cells.len() - 1].iter().enumerate() {
            let width = widths.entry(column).or_insert(0);
            *width = (*width).max(cell_width(cell));
        }
    }
    lines
        .iter()
        .map(|cells| {
            let mut padded: Vec<String> = cells[..cells.len() - 1]
                .iter()
                .enumerate()
                .map(|(column, cell)| fit(cell, widths[&column]))
                .collect();
            padded.push(cells[cells.len() - 1].clone());
            format!("{}{}", marks::MSG_HEADER_INDENT, padded.join(marks::MSG_HEADER_CELL_GAP))
        })
        .collect()
}

/// A header's line with what is on screen at its right end, if anything is hidden.
fn with_places(line: &str, places: &str, width: usize) -> String {
    if places.is_empty() {
        return line.to_string();
    }
    let room = width.saturating_sub(cell_width(places) + 1);
    format!("{} {places}", fit(line, room))
}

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
    if visible.len() == window.item_count {
        return String::new();
    }
    let before = if visible.start > 0 { marks::MSG_MORE_ABOVE } else { "" };
    let after = if visible.end < window.item_count { marks::MSG_MORE_BELOW } else { "" };
    let words = [
        (fill::BEFORE, before.into()),
        (fill::FIRST, (window.item_count - visible.end + 1).into()),
        (fill::LAST, (window.item_count - visible.start).into()),
        (fill::AFTER, after.into()),
    ];
    named(marks::MSG_VOICES_SHOWN, &words)
}

/// The two lines of settings above a melodic or drum pattern's grid across a width, the second ending in the cells
/// the view adds and the steps on screen, from the first to before the last, if some are hidden.
pub fn header_lines(
    cells: &PatternHeaderCells<'_>,
    width: usize,
    (first, last): (usize, usize),
    extra: Vec<String>,
) -> Vec<Text> {
    let first_cells =
        vec![cells.steps_cell(), cells.step_size_cell(), cells.drum_cell(), cells.direction_cell()];
    let mut second_cells = vec![cells.time_signature_cell()];
    second_cells.extend(extra);
    let lines = header_cells(&[first_cells, second_cells]);
    let places = steps_shown_text(cells.pattern().step_count() as usize, first, last);
    let second = with_places(&lines[1], &places, width);
    vec![Text::plain(&lines[0]), Text::plain(&second)]
}

/// The line of settings above a kit's grid across a width, ending in the steps and the voices on screen if some are
/// hidden.
pub fn kit_header(cells: &PatternHeaderCells<'_>, places: &[String], width: usize) -> Text {
    let line = header_cells(&[vec![
        cells.steps_cell(),
        cells.step_size_cell(),
        cells.time_signature_cell(),
        cells.direction_cell(),
    ]])
    .remove(0);
    let hidden: Vec<&str> =
        places.iter().filter(|place| !place.is_empty()).map(String::as_str).collect();
    Text::plain(&with_places(&line, &hidden.join(marks::MSG_HEADER_CELL_GAP), width))
}
