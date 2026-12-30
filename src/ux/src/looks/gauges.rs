// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gauges of fields: the segments that a number lights, the number and the unit beside them, and the room those of
//! one column take, so that its numbers end at one edge and its units start at one.

use std::cmp::Ordering;

use llamatron_core::editing::control::Growth;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_model::fields::shown_numbers::whole_part;
use llamatron_model::fields::shown_rows::gauge_texts;
use llamatron_session::exporting::WHOLE_PERCENT;
use llamatron_strings::{shown, ValueText};

use crate::description::details::{UiFieldControl, UiFieldDescription, UiGaugeTextCells};
use crate::looks::details::{cells, source_cells};
use crate::looks::measures::{GAUGE_CELLS, GAUGE_SEGMENTS, VALUE_GAP_CELLS};

/// What a gauge shows beside its segments, the widest it can show there, and the cells of where its value comes from
/// where a level above gives it.
struct UiGaugeText {
    shown: ValueText,
    widest: UiGaugeTextCells,
    source_cells: u32,
}

impl UiGaugeText {
    /// A text beside a gauge that can show others, its value from no level above.
    fn new(shown: ValueText, others: &[ValueText]) -> UiGaugeText {
        let widest = others.iter().map(text_cells).fold(text_cells(&shown), UiGaugeTextCells::max);
        UiGaugeText { shown, widest, source_cells: 0 }
    }
}

/// The cells of the text of where a row's value comes from where the level above gives it, whether it does so now or not;
/// none where no level above can.
fn source_cells_of(row: &ResolvedRow) -> u32 {
    let source = row.inherited.as_ref().and_then(|(source, _)| source.source_text());
    source_cells(source.as_deref())
}

/// The cells of a text's number and of its unit, the blank between them left to the gap that every column has there.
fn text_cells(text: &ValueText) -> UiGaugeTextCells {
    UiGaugeTextCells { number: cells(&text.number), unit: cells(text.unit.trim_start()) }
}

/// A row's gauge, a text beside it: the number that plays, else what it shows while left out.
pub(super) fn gauge_of(row: &ResolvedRow, shown: ValueText) -> UiFieldControl {
    let growth = row.gauge().map_or(Growth::Even, |gauge| gauge.growth);
    let (number, range) = row.choice_place().unwrap_or_else(|| gauge_number(row));
    let text = UiGaugeText::new(shown, &gauge_texts(row));
    let source_cells = source_cells_of(row);
    gauge_at(growth, number, range, UiGaugeText { source_cells, ..text })
}

/// A gauge of a share of a whole in percent, with room for its widest text.
pub(crate) fn percent_gauge(percent: i64) -> UiFieldControl {
    let text =
        UiGaugeText::new(shown::percent_text(percent), &[shown::percent_text(WHOLE_PERCENT)]);
    gauge_at(Growth::Even, percent, (0, WHOLE_PERCENT), text)
}

/// A gauge at a number of its range, a text beside it: its lit segments are those between where it fills from and the
/// number, as far along as its growth puts it. It fills from zero, marked there, where its range runs either side of
/// zero, else from its lowest; a number off that place lights one segment at least.
fn gauge_at(growth: Growth, number: i64, range: (i64, i64), text: UiGaugeText) -> UiFieldControl {
    let segments_to = |at: i64| growth.share(at, range) * f64::from(GAUGE_SEGMENTS);
    let zero_at = (range.0 < 0 && range.1 > 0)
        .then(|| (segments_to(0).round() as u32).clamp(1, GAUGE_SEGMENTS - 1));
    let origin = if zero_at.is_some() { 0 } else { range.0 };
    let start = zero_at.unwrap_or(0);
    let (lit_from, lit_to) = match number.cmp(&origin) {
        Ordering::Less => ((segments_to(number).floor() as u32).min(start - 1), start),
        Ordering::Equal => (start, start),
        Ordering::Greater => (start, (segments_to(number).ceil() as u32).max(start + 1)),
    };
    let UiGaugeText { shown: ValueText { number, unit }, widest, source_cells } = text;
    let unit = unit.trim_start().to_string();
    UiFieldControl::Gauge { lit_from, lit_to, zero_at, number, unit, widest, source_cells }
}

/// A gauge's number and its range: the number that plays, else what it shows while left out, else its lowest.
fn gauge_number(row: &ResolvedRow) -> (i64, (i64, i64)) {
    let (lowest, highest) = row.range.unwrap_or_default();
    let unset = row.unset_value.as_ref().and_then(whole_part);
    let number = whole_part(row.played()).or(unset).unwrap_or(lowest).clamp(lowest, highest);
    (number, (lowest, highest))
}

/// The cells of the widest number and of the widest unit that any gauge of some fields can show, none where they have
/// no gauge.
pub(super) fn widest_gauge_text<'a>(
    fields: impl IntoIterator<Item = &'a UiFieldDescription>,
) -> UiGaugeTextCells {
    let texts = fields.into_iter().filter_map(|field| match field.control {
        UiFieldControl::Gauge { widest, .. } => Some(widest),
        _ => None,
    });
    texts.fold(UiGaugeTextCells::default(), UiGaugeTextCells::max)
}

/// The cells that a gauge takes with the room its column gives the texts beside its gauges.
pub(super) fn gauge_cells(text: UiGaugeTextCells) -> u32 {
    let unit = if text.unit > 0 { VALUE_GAP_CELLS + text.unit } else { 0 };
    GAUGE_CELLS + VALUE_GAP_CELLS + text.number + unit
}
