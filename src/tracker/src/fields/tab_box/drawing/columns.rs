// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab's columns inside its box: the bands they stand in, each column's lines with the fields beside them, and which
//! columns show where a row of them is wider than the box.

use llamatron_strings::marks;

use crate::fields::controls::{DrawOptions, TABLE_CELL_GAP};
use crate::fields::field::Field;
use crate::fields::field_column::FieldColumn;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::screen::drawing::{cursor_mark, cursor_text, padded, Style, INDENT, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::tab_bar::INSET;

/// How many columns of a row too wide for its box are hidden at its left and at its right.
#[derive(Clone, Copy, Default)]
pub(super) struct Hidden {
    pub(super) left: usize,
    pub(super) right: usize,
}

impl Hidden {
    /// Whether any column is hidden.
    pub(super) fn any(self) -> bool {
        self.left > 0 || self.right > 0
    }
}

pub(super) fn bands(
    looks: &DrawOptions<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<usize>,
) -> (Vec<Text>, Option<usize>, Hidden) {
    let drawn = drawn_columns(looks, tab, inner, cursor);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    let mut lines: Vec<Text> = Vec::new();
    let mut selected = None;
    let mut hidden = Hidden::default();
    for (band_place, band) in bands_of(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        if !lines.is_empty() {
            lines.push(Text::default());
        }
        // The row of columns shows as many as fit, always the cursor's, counting how many are hidden each side.
        let band = if band_place == 0 {
            let cursor_place = band.iter().position(|place| drawn[*place].1.is_some());
            let (start, end) = shown_window(
                &band.iter().map(|place| widths[*place]).collect::<Vec<_>>(),
                inner,
                cursor_place,
            );
            hidden = Hidden {
                left: start,
                right: band.len() - 1 - end,
            };
            band[start..=end].to_vec()
        } else {
            band
        };
        let parts: Vec<&(Vec<Text>, Option<usize>)> =
            band.iter().map(|place| &drawn[*place]).collect();
        let start = lines.len();
        lines.extend(band_lines(&parts));
        for (_, column_selected) in &parts {
            if let Some(line) = column_selected {
                selected = Some(start + line);
            }
        }
    }
    (lines, selected, hidden)
}

/// A band's columns side by side, a gap between them, each padded to its widest line.
fn band_lines(parts: &[&(Vec<Text>, Option<usize>)]) -> Vec<Text> {
    let widths: Vec<usize> = parts
        .iter()
        .map(|(column, _)| column_width(column))
        .collect();
    let height = parts
        .iter()
        .map(|(column, _)| column.len())
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    for row in 0..height {
        let mut line = Text::default();
        for (place, (column, _)) in parts.iter().enumerate() {
            if place > 0 {
                line.append(COLUMN_GAP, Style::PLAIN);
            }
            let part = column.get(row).cloned().unwrap_or_default();
            let used = part.cell_len();
            line.append_text(&part);
            line.append(&SPACE.repeat(widths[place] - used), Style::PLAIN);
        }
        lines.push(line);
    }
    lines
}

pub(super) fn drawn_columns(
    looks: &DrawOptions<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<usize>,
) -> Vec<(Vec<Text>, Option<usize>)> {
    let mut drawn = Vec::new();
    let mut first = 0;
    for column in &tab.columns {
        let count = column.field_count();
        let within = cursor
            .filter(|place| first <= *place && *place < first + count)
            .map(|place| place - first);
        drawn.push(column_lines(looks, column, inner, within));
        first += count;
    }
    let boxed: Vec<usize> = (0..tab.columns.len())
        .filter(|place| tab.columns[*place].boxed)
        .collect();
    if boxed.is_empty() {
        return drawn;
    }
    let width = boxed
        .iter()
        .map(|place| column_width(&drawn[*place].0))
        .max()
        .unwrap_or(0);
    let height = boxed
        .iter()
        .map(|place| drawn[*place].0.len())
        .max()
        .unwrap_or(0);
    for place in boxed {
        let (lines, selected) = drawn[place].clone();
        drawn[place] = in_a_box(&lines, selected, width, height);
    }
    drawn
}

pub(super) fn footer_columns(tab: &Tab) -> Vec<usize> {
    (0..tab.columns.len())
        .filter(|place| tab.columns[*place].footer)
        .collect()
}

/// The first and last of a row of columns of widths to show in a box's inner width: every one where all fit; otherwise
/// from the first as far as fit where the cursor's column is among them, else ending on the cursor's column, reaching
/// back as far as fit, then on to the right as far as fit.
fn shown_window(widths: &[usize], inner: usize, cursor: Option<usize>) -> (usize, usize) {
    if widths.is_empty() {
        return (0, 0);
    }
    let fits = |start: usize, end: usize| band_width(&widths[start..=end]) <= inner;
    let target = cursor.unwrap_or(0);
    let mut start = 0;
    if !fits(0, target) {
        start = target;
        while start > 0 && fits(start - 1, target) {
            start -= 1;
        }
    }
    let mut end = target.max(start);
    while end + 1 < widths.len() && fits(start, end + 1) {
        end += 1;
    }
    (start, end)
}

fn band_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + COLUMN_GAP.len() * widths.len().saturating_sub(1)
}

/// The bands a tab's columns stand in: every column in one row, then each footer in a row of its own under it.
pub(super) fn bands_of(widths: &[usize], footers: &[usize]) -> Vec<Vec<usize>> {
    let row: Vec<usize> = (0..widths.len())
        .filter(|place| !footers.contains(place))
        .collect();
    let mut bands = Vec::new();
    if !row.is_empty() {
        bands.push(row);
    }
    bands.extend(footers.iter().map(|footer| vec![*footer]));
    bands
}

fn column_lines(
    looks: &DrawOptions<'_>,
    column: &TabColumn,
    inner: usize,
    cursor: Option<usize>,
) -> (Vec<Text>, Option<usize>) {
    // A table's rows keep only the table's own gap after their labels, as their cells carry no padding.
    let gap = if column.fields.iter().all(Field::is_table_row) {
        TABLE_CELL_GAP
    } else {
        COLUMN_GAP
    };
    let fields = FieldColumn {
        fields: &column.fields,
        gap,
        cursor,
        width: inner,
    };
    let label_width = fields.label_width(looks);
    let mut lines = Vec::new();
    if let Some(heading) = &column.heading {
        lines.push(Text::styled(&format!("{INDENT}{heading}"), Style::BOLD));
    }
    let above = lines.len();
    let drawn = fields.drawn(looks);
    let mut selected = drawn.selected.map(|line| above + line);
    let starts: Vec<usize> = drawn.starts.iter().map(|start| above + start).collect();
    lines.extend(drawn.lines);
    if !column.beside.is_empty() {
        let beside_cursor = cursor.and_then(|place| place.checked_sub(column.fields.len()));
        let drawn = ColumnLines {
            lines: &mut lines,
            starts: &starts,
        };
        if let Some(line) = beside_lines(column, drawn, label_width, beside_cursor) {
            selected = Some(line);
        }
    }
    (lines, selected)
}

/// The widest value a field can show, every choice included, with the picker's mark where it has one, so that what
/// stands beside it never moves as the value changes.
fn widest_value(field: &Field) -> usize {
    let names = field.choice_labels();
    let shown = names.iter().map(|name| cell_width(name)).max();
    let mark = if field.opens_picker() {
        cell_width(marks::MSG_PICKER_MARK)
    } else {
        0
    };
    cell_width(&padded("")) + shown.unwrap_or(0).max(cell_width(field.value())) + mark
}

/// A column's drawn lines, and the line each of its fields starts on.
struct ColumnLines<'a> {
    lines: &'a mut [Text],
    starts: &'a [usize],
}

/// The fields beside a column's own drawn onto the lines of the fields they stand beside, in a column of their own past
/// the widest the fields they stand beside can be: each its label and value, or its label over a dash where it has no field.
/// Gives the line the cursor is on where it is on one of them.
fn beside_lines(
    column: &TabColumn,
    drawn: ColumnLines<'_>,
    label_width: usize,
    cursor: Option<usize>,
) -> Option<usize> {
    let ColumnLines { lines, starts } = drawn;
    let not_here = false;
    // Past the widest the fields with something beside them can be; a field with nothing beside it may run under.
    let main_width = column
        .beside
        .iter()
        .filter_map(|beside| column.fields.get(beside.of).map(|field| (beside.of, field)))
        .map(|(of, field)| {
            let drawn = starts
                .get(of)
                .and_then(|start| lines.get(*start))
                .map_or(0, Text::cell_len);
            drawn.max(cell_width(cursor_mark(not_here)) + label_width + widest_value(field))
        })
        .max()
        .unwrap_or(0);
    let beside_label = column
        .beside
        .iter()
        .map(|beside| cell_width(&beside.label))
        .max()
        .unwrap_or(0)
        + COLUMN_GAP.len();
    let value_width = column
        .beside
        .iter()
        .filter_map(|beside| beside.field.as_ref())
        .map(widest_value)
        .max()
        .unwrap_or(0)
        .max(cell_width(&padded(marks::MSG_NOTHING_BESIDE)));
    let mut selected = None;
    let mut stopping = 0;
    for beside in &column.beside {
        let Some(line) = starts
            .get(beside.of)
            .and_then(|start| lines.get_mut(*start))
        else {
            continue;
        };
        let here = beside.field.is_some() && cursor == Some(stopping);
        let used = line.cell_len();
        line.append(&SPACE.repeat(main_width.saturating_sub(used)), Style::PLAIN);
        line.append_text(&cursor_text(here));
        let label_style = if here { Style::BOLD } else { Style::PLAIN };
        match &beside.field {
            Some(field) => {
                line.append(
                    &crate::screen::text::padded(&beside.label, beside_label),
                    label_style,
                );
                line.append(&padded(field.value()), Style::PLAIN);
                if here {
                    selected = Some(starts[beside.of]);
                }
                stopping += 1;
            }
            None => {
                line.append(
                    &crate::screen::text::padded(&beside.label, beside_label),
                    Style::DIM,
                );
                line.append(
                    &format!("{:^value_width$}", marks::MSG_NOTHING_BESIDE),
                    Style::DIM,
                );
            }
        }
    }
    selected
}

pub(super) fn column_width(lines: &[Text]) -> usize {
    lines.iter().map(Text::cell_len).max().unwrap_or(0)
}

/// The space between two columns of a band.
pub(super) const COLUMN_GAP: &str = INDENT;

fn in_a_box(
    lines: &[Text],
    selected: Option<usize>,
    width: usize,
    height: usize,
) -> (Vec<Text>, Option<usize>) {
    let frame = Frame::of(Weight::Light);
    let inside = width + INSET.len() * BOX_SIDES;
    let mut boxed = vec![Text::styled(&frame.edge(Edge::Top, inside), Style::DIM)];
    for row in 0..height {
        // The bar alone is dim: a line made styled would dim everything appended to it, the fields in the box too.
        let mut line = Text::default();
        line.append(&format!("{}{INSET}", frame.bar()), Style::DIM);
        let part = lines.get(row).cloned().unwrap_or_default();
        let used = part.cell_len();
        line.append_text(&part);
        line.append(
            &format!("{}{INSET}", SPACE.repeat(width - used)),
            Style::PLAIN,
        );
        line.append(frame.bar(), Style::DIM);
        boxed.push(line);
    }
    boxed.push(Text::styled(&frame.edge(Edge::Bottom, inside), Style::DIM));
    (boxed, selected.map(|line| line + 1))
}
