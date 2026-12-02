// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws strip: a draw's slots in a box, a line of their numbers over a line of their values, as many as fit the
//! width with the cursor's kept in sight, the slot the draw last took its value from lit while the song plays.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::fields::controls::{
    cell_under_cursor, cells_keys, map_each, pad_right, Control, DrawOptions, RowDrawing,
};
use crate::fields::field::{Field, KeysAt};
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{cursor_mark, cursor_text, padded, Style};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::viewport::Window;

/// The strip's two edges.
const STRIP_EDGES: usize = 2;
const STRIP_PAD: &str = "    ";
const STRIP_LABEL_WIDTH: usize = 7;
const STRIP_CELL_WIDTH: usize = 5;
/// The line of a strip's six its values stand on, under a blank line, its top edge, its numbers and a rule.
const VALUES_LINE: usize = 4;

#[derive(Clone, Debug)]
pub(crate) struct StripControl {
    /// The slots' values.
    pub(crate) cells: Vec<Field>,
    /// The slot lit while the song plays.
    pub(crate) lit: Option<usize>,
}

/// The slots of a strip that fit its width: the first of them among the strip's, and how many.
struct VisibleSlots {
    first: usize,
    count: usize,
}

impl VisibleSlots {
    /// The slots that fit a width, around the cursor's where the cursor is on the strip, else from the first.
    fn of(slots: usize, cell_here: Option<usize>, width: usize) -> VisibleSlots {
        let taken = STRIP_PAD.len() + STRIP_LABEL_WIDTH + STRIP_EDGES;
        let room = width.saturating_sub(taken) / (STRIP_CELL_WIDTH + 1);
        let count = room.min(slots).max(1);
        let first = match cell_here {
            Some(cell) => Window::centered_on(slots, cell, count).start,
            None => 0,
        };
        VisibleSlots { first, count }
    }

    /// The widths of the strip's columns: its labels', then each shown slot's.
    fn widths(&self) -> Vec<usize> {
        let mut widths = vec![STRIP_LABEL_WIDTH];
        widths.extend(vec![STRIP_CELL_WIDTH; self.count]);
        widths
    }
}

/// A slot's number or value as its cell shows it.
fn slot_text(value: &str) -> String {
    named(marks::MSG_DRAW_STRIP_CELL, &[(fill::VALUE, value.into())])
}

/// One of the strip's rules, across its columns.
fn rule(edge: Edge, widths: &[usize]) -> Text {
    let rule = Frame::of(Weight::Light).rule(edge, widths);
    Text::styled(&format!("{STRIP_PAD}{rule}"), Style::DIM)
}

/// A line's label in its column, after the strip's left edge.
fn line_label(name: &str) -> String {
    let bar = Frame::of(Weight::Light).bar();
    let label = pad_right(&padded(name), STRIP_LABEL_WIDTH);
    format!("{bar}{label}")
}

/// What the line of values starts with: the cursor's mark, then the rest of the strip's space before its left edge.
fn values_start(here: bool) -> Text {
    let mark_width = cell_width(cursor_mark(here)).min(STRIP_PAD.len());
    let mut values = cursor_text(here);
    values.append(&STRIP_PAD[mark_width..], Style::PLAIN);
    values
}

impl StripControl {
    /// How a slot's value is drawn: reversed under the cursor, lit where the draw last took its value from it.
    fn slot_style(&self, slot: usize, cell_here: Option<usize>) -> &'static str {
        let on_cursor = cell_here == Some(slot);
        let is_lit = self.lit == Some(slot);
        if on_cursor && is_lit {
            return Style::DRAW_LIGHT_REVERSED;
        }
        if on_cursor {
            return Style::REVERSE;
        }
        if is_lit {
            return Style::DRAW_LIGHT;
        }
        Style::PLAIN
    }
}

impl Control for StripControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, strip: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        let cell_here = cell_under_cursor(strip, looks, place.is_selected);
        let shown = VisibleSlots::of(self.cells.len(), cell_here, place.width);
        let widths = shown.widths();
        let bar = Frame::of(Weight::Light).bar();
        let mut numbers = Text::plain(STRIP_PAD);
        numbers.append(&line_label(labels::MSG_DRAW_STRIP_SLOT_ROW), Style::DIM);
        let mut values = values_start(place.is_selected);
        values.append(&line_label(labels::MSG_DRAW_STRIP_VALUE_ROW), Style::DIM);
        let shown_slots = self.cells.iter().enumerate().skip(shown.first);
        for (slot, cell) in shown_slots.take(shown.count) {
            numbers.append(bar, Style::DIM);
            numbers.append(&slot_text(&(slot + 1).to_string()), Style::DIM);
            values.append(bar, Style::DIM);
            values.append(&slot_text(cell.value()), self.slot_style(slot, cell_here));
        }
        numbers.append(bar, Style::DIM);
        values.append(bar, Style::DIM);
        vec![
            Text::default(),
            rule(Edge::Top, &widths),
            numbers,
            rule(Edge::Between, &widths),
            values,
            rule(Edge::Bottom, &widths),
        ]
    }

    fn cursor_line(&self) -> usize {
        VALUES_LINE
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    fn is_cells(&self) -> bool {
        true
    }

    fn cells(&self) -> &[Field] {
        &self.cells
    }

    fn map_cells(&mut self, change: &dyn Fn(Field) -> Field) {
        map_each(&mut self.cells, change);
    }

    fn row_keys(&self, _row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        cells_keys(&self.cells, at)
    }
}
