// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a settings page's fields are drawn: a setting as its label and value on one line with the cursor's mark before
//! it, a button boxed, a heading, a row of cells, a table's row, the statement table and the Draws strip. The tab box
//! that holds them is a widget of its own.

use llamatron_names::fill;
use llamatron_strings::{labels, legends, marks, named};

use crate::forms::nodes::{Drawn, Field, Kind};
use crate::ui::drawing::{cursor_mark, cursor_text, padded, Style, INDENT, SPACE};
use crate::ui::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::Settable;
use crate::widgets::controls::setting::SettingLine;
use crate::widgets::panels::frame::Edge;
use crate::widgets::panels::frame::Frame;
use crate::widgets::viewport::Window;

const CELL_GAP: &str = "  ";
/// The space between a table's cells, and after its rows' labels: its cells carry no padding of their own, so that a
/// table of five pickers, such as the Mod Matrix's lanes, fits a box at 80 columns.
pub(crate) const TABLE_CELL_GAP: &str = SPACE;
/// The strip's two edges.
const STRIP_EDGES: usize = 2;
const STRIP_PAD: &str = "    ";
const STRIP_LABEL_WIDTH: usize = 7;
const STRIP_CELL_WIDTH: usize = 5;

/// What drawing a field asks of its page: the cell the cursor is on in a row of cells, and whether a heading is open.
pub struct Looks<'a> {
    pub cell: usize,
    pub open: &'a dyn Fn(&Field) -> bool,
}

fn ljust(text: &str, width: usize) -> String {
    format!("{text:<width$}")
}

/// Where a field is drawn: whether the cursor is on it, how wide its label column is, and how wide it may be.
#[derive(Clone, Copy)]
pub struct FieldPlace {
    pub here: bool,
    pub label_width: usize,
    pub width: usize,
}

/// The lines a field is drawn as in its place.
pub fn field_lines(field: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
    let FieldPlace {
        here,
        label_width,
        width,
    } = place;
    let (caption_here, label_open) = (false, false);
    match &field.drawn {
        Drawn::Button => {
            let button = Button::new(&field.key_name, &field.label);
            let row = ButtonRow::new(vec![button], here.then_some(0));
            row.boxed_lines().iter().map(indented).collect()
        }
        Drawn::Heading => match &field.kind {
            Kind::Heading(heading) => vec![heading.line((looks.open)(field), here, label_width)],
            _ => Vec::new(),
        },
        Drawn::Cells => vec![cells_line(field, looks, here, label_width)],
        Drawn::TableRow { widths } => vec![table_row_line(field, looks, place, widths)],
        Drawn::CaptionedTableRow {
            widths,
            caption,
            headings,
        } => {
            let mut line = Text::default();
            line.append_text(&cursor_text(caption_here));
            line.append(&crate::ui::text::padded(caption, label_width), Style::BOLD);
            for (place, heading) in headings.iter().enumerate() {
                let room = widths.get(place).copied().unwrap_or(0);
                line.append(&crate::ui::text::padded(heading, room), Style::BOLD);
                line.append(TABLE_CELL_GAP, Style::PLAIN);
            }
            vec![line, table_row_line(field, looks, place, widths)]
        }
        Drawn::Strip { lit } => strip_lines(
            field,
            looks,
            StripDrawn {
                here,
                width,
                lit: *lit,
            },
        ),
        Drawn::StatementRow { first, last } => {
            let place = TablePlace {
                first: *first,
                last: *last,
            };
            statement_row_lines(field, looks, here, place)
        }
        Drawn::SettingLine | Drawn::TabRow => {
            let setting = SettingLine {
                label: field.drawn_label(label_open),
                label_width,
                value: field.value().to_string(),
                here,
                chooses: field.enter_what == legends::What::CHOOSE,
                settable: Settable::Yes,
            };
            vec![setting.line()]
        }
    }
}

/// Each column's width in a table of statements: its widest value, padded, with room for the picker's mark.
fn statement_cell_widths() -> Vec<usize> {
    let room = cell_width(&padded("")) + cell_width(&padded(marks::MSG_PICKER_MARK)) - 1;
    crate::pages::pattern::statements::part_widths()
        .iter()
        .map(|width| room + width)
        .collect()
}

/// A rule of the statement table at an edge, across its cells.
fn statement_rule(edge: Edge) -> Text {
    let rule = Frame::of(Weight::Light).rule(edge, &statement_cell_widths());
    Text::plain(&format!("{INDENT}{rule}"))
}

/// Where a row stands in the statement table, which says the rules drawn over and under it.
#[derive(Clone, Copy)]
struct TablePlace {
    first: bool,
    last: bool,
}

/// A row of the statement table, a rule under it and, on the first row, one over it.
fn statement_row_lines(row: &Field, looks: &Looks<'_>, here: bool, place: TablePlace) -> Vec<Text> {
    let TablePlace { first, last } = place;
    let bar = Frame::of(Weight::Light).bar();
    let mut line = Text::default();
    line.append_text(&cursor_text(here));
    line.append(bar, Style::PLAIN);
    for (place, cell_width) in statement_cell_widths().into_iter().enumerate() {
        let mut cell = Text::default();
        if let Some(field) = row.cells.get(place) {
            let on_cell = here && place == looks.cell.min(row.cells.len() - 1);
            cell.append(
                &padded(field.value().trim_end()),
                if on_cell {
                    Style::REVERSE
                } else {
                    Style::PLAIN
                },
            );
            if field.enter_what == legends::What::CHOOSE {
                cell.append(marks::MSG_PICKER_MARK, Style::DIM);
            }
        }
        let filled = cell.cell_len();
        line.append_text(&cell);
        line.append(
            &SPACE.repeat(cell_width.saturating_sub(filled)),
            Style::PLAIN,
        );
        line.append(bar, Style::PLAIN);
    }
    let under = if last {
        statement_rule(Edge::Bottom)
    } else {
        statement_rule(Edge::Between)
    };
    if first {
        vec![statement_rule(Edge::Top), line, under]
    } else {
        vec![line, under]
    }
}

fn indented(line: &Text) -> Text {
    let mut result = Text::plain(INDENT);
    result.append_text(line);
    result
}

fn cells_line(row: &Field, looks: &Looks<'_>, here: bool, label_width: usize) -> Text {
    let closed = false;
    let mut line = Text::default();
    line.append_text(&cursor_text(here));
    line.append(
        &ljust(&row.drawn_label(closed), label_width),
        if here { Style::BOLD } else { Style::PLAIN },
    );
    for (place, cell) in row.cells.iter().enumerate() {
        let on_cell = here && place == looks.cell.min(row.cells.len() - 1);
        line.append(
            &padded(cell.value()),
            if on_cell {
                Style::REVERSE
            } else {
                Style::PLAIN
            },
        );
        if cell.enter_what == legends::What::CHOOSE {
            line.append(marks::MSG_PICKER_MARK, Style::DIM);
        }
        line.append(CELL_GAP, Style::PLAIN);
    }
    line
}

/// A table's row in its place: the cursor's mark, its label in its column, then each cell as wide as its column, the
/// cell under the cursor reversed.
fn table_row_line(row: &Field, looks: &Looks<'_>, place: FieldPlace, widths: &[usize]) -> Text {
    let FieldPlace {
        here, label_width, ..
    } = place;
    let closed = false;
    let mut line = Text::default();
    line.append_text(&cursor_text(here));
    let label_style = if here { Style::BOLD } else { Style::PLAIN };
    line.append(
        &crate::ui::text::padded(&row.drawn_label(closed), label_width),
        label_style,
    );
    let cell_here = looks.cell.min(row.cells.len().saturating_sub(1));
    for (place, cell) in row.cells.iter().enumerate() {
        let style = if here && place == cell_here {
            Style::REVERSE
        } else {
            Style::PLAIN
        };
        line.append(cell.value(), style);
        let mut used = cell_width(cell.value());
        if cell.enter_what == legends::What::CHOOSE {
            let mark = picker_suffix();
            line.append(&mark, Style::DIM);
            used += cell_width(&mark);
        }
        let room = widths.get(place).copied().unwrap_or(used);
        line.append(&SPACE.repeat(room.saturating_sub(used)), Style::PLAIN);
        line.append(TABLE_CELL_GAP, Style::PLAIN);
    }
    line
}

/// What follows a picker's value in a table's cell: a space and the picker's mark.
pub(crate) fn picker_suffix() -> String {
    format!("{SPACE}{}", marks::MSG_PICKER_MARK)
}

/// One column of a table of settings, as its widths are worked out: its heading, every value its cells can show, and
/// whether its cells are pickers.
pub struct TableColumn<'a> {
    pub heading: &'a str,
    pub values: Vec<String>,
    pub picker: bool,
}

/// Each column's width in a table of settings: its heading's, or its widest value's with a picker's mark, every value
/// it can show counted, so that the columns never move as values change.
pub fn table_widths(columns: &[TableColumn<'_>]) -> Vec<usize> {
    columns
        .iter()
        .map(|column| {
            let mark = if column.picker {
                cell_width(&picker_suffix())
            } else {
                0
            };
            let widest = column
                .values
                .iter()
                .map(|value| cell_width(value) + mark)
                .max()
                .unwrap_or(0);
            widest.max(cell_width(column.heading))
        })
        .collect()
}

fn slot_text(value: &str) -> String {
    named(marks::MSG_DRAW_STRIP_CELL, &[(fill::VALUE, value.into())])
}

/// How the Draws strip is drawn: whether the cursor is on it, how wide it may be, and the cell lit while it plays.
#[derive(Clone, Copy)]
struct StripDrawn {
    here: bool,
    width: usize,
    lit: Option<usize>,
}

fn strip_lines(strip: &Field, looks: &Looks<'_>, drawn: StripDrawn) -> Vec<Text> {
    let StripDrawn { here, width, lit } = drawn;
    let count = strip.cells.len();
    let room = width.saturating_sub(STRIP_PAD.len() + STRIP_LABEL_WIDTH + STRIP_EDGES)
        / (STRIP_CELL_WIDTH + 1);
    let shown = room.min(count).max(1);
    let cell = looks.cell.min(count.saturating_sub(1));
    let first = if here {
        Window::centered_on(count, cell, shown).start
    } else {
        0
    };
    let frame = Frame::of(Weight::Light);
    let mut widths = vec![STRIP_LABEL_WIDTH];
    widths.extend(vec![STRIP_CELL_WIDTH; shown]);
    let edge = |at: Edge| {
        Text::styled(
            &format!("{STRIP_PAD}{}", frame.rule(at, &widths)),
            Style::DIM,
        )
    };
    let (top, rule, bottom) = (edge(Edge::Top), edge(Edge::Between), edge(Edge::Bottom));
    let bar = frame.bar();
    let mut numbers = Text::plain(STRIP_PAD);
    numbers.append(
        &format!(
            "{}{}",
            bar,
            ljust(&padded(labels::MSG_DRAW_STRIP_SLOT_ROW), STRIP_LABEL_WIDTH)
        ),
        Style::DIM,
    );
    let mark = cursor_mark(here);
    let mut values = cursor_text(here);
    values.append(
        &STRIP_PAD[cell_width(mark).min(STRIP_PAD.len())..],
        Style::PLAIN,
    );
    values.append(
        &format!(
            "{}{}",
            bar,
            ljust(&padded(labels::MSG_DRAW_STRIP_VALUE_ROW), STRIP_LABEL_WIDTH)
        ),
        Style::DIM,
    );
    for (place, slot) in strip.cells.iter().enumerate().skip(first).take(shown) {
        numbers.append(bar, Style::DIM);
        numbers.append(&slot_text(&(place + 1).to_string()), Style::DIM);
        values.append(bar, Style::DIM);
        let on_cursor = here && place == cell;
        let is_lit = Some(place) == lit;
        let style = match (on_cursor, is_lit) {
            (true, true) => Style::DRAW_LIGHT_REVERSED,
            (true, false) => Style::REVERSE,
            (false, true) => Style::DRAW_LIGHT,
            _ => Style::PLAIN,
        };
        values.append(&slot_text(slot.value()), style);
    }
    numbers.append(bar, Style::DIM);
    values.append(bar, Style::DIM);
    vec![Text::default(), top, numbers, rule, values, bottom]
}
