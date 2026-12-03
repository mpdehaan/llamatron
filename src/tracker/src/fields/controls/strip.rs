// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the slots of a draw on the Draws page.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::fields::controls::{
    cell_under_cursor, cells_keys, pad_right, Control, DrawOptions, RowDrawing,
};
use crate::fields::field::{Field, KeyContext};
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{cursor_mark, cursor_text, padded, Style};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::viewport::center_item;

const STRIP_EDGES: usize = 2;
const STRIP_PAD: &str = "    ";
const STRIP_LABEL_WIDTH: usize = 7;
const STRIP_CELL_WIDTH: usize = 5;
const VALUES_LINE: usize = 4;

#[derive(Clone, Debug)]
pub(crate) struct StripControl {
    pub(crate) cells: Vec<Field>,
    pub(crate) lit: Option<usize>,
}

struct VisibleSlots {
    first: usize,
    count: usize,
}

impl VisibleSlots {
    fn fit(slots: usize, cell_with_cursor: Option<usize>, width: usize) -> VisibleSlots {
        let used_width = STRIP_PAD.len() + STRIP_LABEL_WIDTH + STRIP_EDGES;
        let max_count = width.saturating_sub(used_width) / (STRIP_CELL_WIDTH + 1);
        let count = max_count.min(slots).max(1);
        let first = match cell_with_cursor {
            Some(cell) => center_item(slots, cell, count).start,
            None => 0,
        };
        VisibleSlots { first, count }
    }

    fn widths(&self) -> Vec<usize> {
        let mut widths = vec![STRIP_LABEL_WIDTH];
        widths.extend(vec![STRIP_CELL_WIDTH; self.count]);
        widths
    }
}

fn slot_text(value: &str) -> String {
    named(marks::MSG_DRAW_STRIP_CELL, &[(fill::VALUE, value.into())])
}

fn rule(edge: Edge, widths: &[usize]) -> Text {
    let rule = Frame::new(Weight::Light).rule(edge, widths);
    Text::styled(&format!("{STRIP_PAD}{rule}"), Style::DIM)
}

fn line_label(name: &str) -> String {
    let bar = Frame::new(Weight::Light).bar();
    let label = pad_right(&padded(name), STRIP_LABEL_WIDTH);
    format!("{bar}{label}")
}

fn values_start(has_cursor: bool) -> Text {
    let mark_width = cell_width(cursor_mark(has_cursor)).min(STRIP_PAD.len());
    let mut values = cursor_text(has_cursor);
    values.append(&STRIP_PAD[mark_width..], Style::PLAIN);
    values
}

impl StripControl {
    fn slot_style(&self, slot: usize, cell_with_cursor: Option<usize>) -> &'static str {
        let on_cursor = cell_with_cursor == Some(slot);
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

    fn lines(&self, strip: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let cell_with_cursor = cell_under_cursor(strip, options, drawing.is_selected);
        let visible = VisibleSlots::fit(self.cells.len(), cell_with_cursor, drawing.width);
        let widths = visible.widths();
        let bar = Frame::new(Weight::Light).bar();
        let mut numbers = Text::plain(STRIP_PAD);
        numbers.append(&line_label(labels::MSG_DRAW_STRIP_SLOT_ROW), Style::DIM);
        let mut values = values_start(drawing.is_selected);
        values.append(&line_label(labels::MSG_DRAW_STRIP_VALUE_ROW), Style::DIM);
        let shown_slots = self.cells.iter().enumerate().skip(visible.first);
        for (slot, cell) in shown_slots.take(visible.count) {
            numbers.append(bar, Style::DIM);
            numbers.append(&slot_text(&(slot + 1).to_string()), Style::DIM);
            values.append(bar, Style::DIM);
            values.append(
                &slot_text(cell.value()),
                self.slot_style(slot, cell_with_cursor),
            );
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

    fn row_keys(&self, _row: &Field, at: &KeyContext) -> Vec<KeyItem> {
        cells_keys(&self.cells, at)
    }
}
