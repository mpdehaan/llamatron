// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the strip of a draw's slots: a row of the slots' numbers over a row of their values, boxed, as many as fit.

use llamatron_strings::{labels, marks};

use crate::drawing::boxes::Weight;
use crate::drawing::frame::{Frame, FrameEdge};
use crate::drawing::text::{cell_width, Text};
use crate::drawing::{cursor_mark, cursor_text, padded, Styles};
use crate::prelude::*;

const STRIP_EDGES: usize = 2;
const STRIP_PAD: &str = "    ";
const STRIP_LABEL_WIDTH: usize = 7;
const STRIP_CELL_WIDTH: usize = 5;

/// The slots of a strip to draw: each slot's value as its cell shows it, the first shown and how many, the slot the
/// cursor is on, the slot lit while the draw plays, and whether the strip's row has the cursor.
pub struct SlotStrip<'a> {
    pub values: &'a [String],
    pub first: usize,
    pub count: usize,
    pub cursor: Option<usize>,
    pub lit: Option<usize>,
    pub has_cursor: bool,
}

/// How many slots a strip fits across a width, at least one.
pub fn slots_fitting(width: usize) -> usize {
    let used_width = STRIP_PAD.len() + STRIP_LABEL_WIDTH + STRIP_EDGES;
    (width.saturating_sub(used_width) / (STRIP_CELL_WIDTH + 1)).max(1)
}

fn slot_text(value: &str) -> String {
    named(marks::MSG_DRAW_STRIP_CELL, &[(fill::VALUE, value.into())])
}

fn rule(edge: FrameEdge, widths: &[usize]) -> Text {
    let rule = Frame::new(Weight::Light).rule(edge, widths);
    Text::styled(&format!("{STRIP_PAD}{rule}"), Styles::DIM)
}

fn line_label(name: &str) -> String {
    let bar = Frame::new(Weight::Light).bar();
    let label = format!("{:<width$}", padded(name), width = STRIP_LABEL_WIDTH);
    format!("{bar}{label}")
}

fn values_start(has_cursor: bool) -> Text {
    let mark_width = cell_width(cursor_mark(has_cursor)).min(STRIP_PAD.len());
    let mut values = cursor_text(has_cursor);
    values.append(&STRIP_PAD[mark_width..], Styles::PLAIN);
    values
}

impl SlotStrip<'_> {
    fn slot_style(&self, slot: usize) -> &'static str {
        let on_cursor = self.cursor == Some(slot);
        let is_lit = self.lit == Some(slot);
        match (on_cursor, is_lit) {
            (true, true) => Styles::DRAW_LIGHT_REVERSED,
            (true, false) => Styles::REVERSE,
            (false, true) => Styles::DRAW_LIGHT,
            (false, false) => Styles::PLAIN,
        }
    }

    /// The strip's lines: a blank, then its box of the slots' numbers over their values.
    pub fn lines(&self) -> Vec<Text> {
        let mut widths = vec![STRIP_LABEL_WIDTH];
        widths.extend(vec![STRIP_CELL_WIDTH; self.count]);
        let bar = Frame::new(Weight::Light).bar();
        let mut numbers = Text::plain(STRIP_PAD);
        numbers.append(&line_label(labels::MSG_DRAW_STRIP_SLOT_ROW), Styles::DIM);
        let mut values = values_start(self.has_cursor);
        values.append(&line_label(labels::MSG_DRAW_STRIP_VALUE_ROW), Styles::DIM);
        let shown_slots = self.values.iter().enumerate().skip(self.first);
        for (slot, value) in shown_slots.take(self.count) {
            numbers.append(bar, Styles::DIM);
            numbers.append(&slot_text(&(slot + 1).to_string()), Styles::DIM);
            values.append(bar, Styles::DIM);
            values.append(&slot_text(value), self.slot_style(slot));
        }
        numbers.append(bar, Styles::DIM);
        values.append(bar, Styles::DIM);
        vec![
            Text::default(),
            rule(FrameEdge::Top, &widths),
            numbers,
            rule(FrameEdge::Between, &widths),
            values,
            rule(FrameEdge::Bottom, &widths),
        ]
    }
}
