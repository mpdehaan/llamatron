// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a settings page's fields are drawn: a
//! setting as its label and value on one line with the cursor's mark before it, a button boxed, a heading, a row of cells,
//! and a tab box with its row of tabs over the chosen tab's settings.

#[cfg(test)]
use llamatron_names::file_format;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, marks, named};

use crate::drawing::{cursor_mark, padded, BoxCharacters as Box, Style, INDENT, SPACE};
use crate::forms::nodes::{Drawn, Field};
use crate::forms::tab_box::{Spot, Tab, TabBox, TabColumn, ON_TAB_ROW, TOP_BAND};
use crate::text::{cell_width, Text};
use crate::widgets::viewport::Follow;
use crate::widgets::viewport::Window;

const CELL_GAP: &str = "  ";
/// The space between a table's cells, and after its rows' labels: its cells carry no padding of their own, so that a
/// table of five pickers, such as the Mod Matrix's lanes, fits a box at 80 columns.
const TABLE_CELL_GAP: &str = SPACE;
const COLUMN_GAP: &str = INDENT;
const MOST_REMARKS: usize = 3;
const SIDES: usize = 2;
const INSET: &str = SPACE;
const TAB_ROW_LINES: usize = 3;
const NAME_LINE: usize = 1;
const SPACE_UNDER: usize = 1;
/// The strip's two edges, and the bottom line of a button's three.
const STRIP_EDGES: usize = 2;
const BOTTOM_LINE: usize = 2;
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
            let row = button_row(
                &[(field.key_name.clone(), field.label.clone())],
                if here { Some(0) } else { None },
            );
            row.into_iter().map(|line| indented(&line)).collect()
        }
        Drawn::Heading => {
            let mut line = Text::default();
            line.append(cursor_mark(here), Style::PLAIN);
            line.append(
                &ljust(&field.drawn_label((looks.open)(field)), label_width),
                Style::BOLD,
            );
            line.append(&padded(&field.heading_value()), Style::DIM);
            vec![line]
        }
        Drawn::Cells => vec![cells_line(field, looks, here, label_width)],
        Drawn::TableRow { widths } => vec![table_row_line(field, looks, here, label_width, widths)],
        Drawn::CaptionedTableRow {
            widths,
            caption,
            headings,
        } => {
            let mut line = Text::default();
            line.append(cursor_mark(caption_here), Style::PLAIN);
            line.append(&crate::text::padded(caption, label_width), Style::BOLD);
            for (place, heading) in headings.iter().enumerate() {
                let room = widths.get(place).copied().unwrap_or(0);
                line.append(&crate::text::padded(heading, room), Style::BOLD);
                line.append(TABLE_CELL_GAP, Style::PLAIN);
            }
            vec![
                line,
                table_row_line(field, looks, here, label_width, widths),
            ]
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
            statement_row_lines(field, looks, here, *first, *last)
        }
        Drawn::SettingLine | Drawn::TabRow => {
            let mut line = Text::default();
            line.append(cursor_mark(here), Style::PLAIN);
            line.append(
                &ljust(&field.drawn_label(label_open), label_width),
                if here { Style::BOLD } else { Style::PLAIN },
            );
            line.append(&padded(field.value()), Style::PLAIN);
            if field.enter_what == legends::What::CHOOSE {
                line.append(marks::MSG_PICKER_MARK, Style::DIM);
            }
            vec![line]
        }
    }
}

/// Each column's width in a table of statements: its widest value, padded, with room for the picker's mark.
fn statement_cell_widths() -> Vec<usize> {
    let room = cell_width(&padded("")) + cell_width(&padded(marks::MSG_PICKER_MARK)) - 1;
    crate::forms::statements::part_widths()
        .iter()
        .map(|width| room + width)
        .collect()
}

fn statement_rule(left: &str, joint: &str, right: &str) -> Text {
    let widths = statement_cell_widths();
    let parts: Vec<String> = widths
        .iter()
        .map(|width| Box::RULE.repeat(*width))
        .collect();
    Text::plain(&format!("{INDENT}{left}{}{right}", parts.join(joint)))
}

fn statement_row_lines(
    row: &Field,
    looks: &Looks<'_>,
    here: bool,
    first: bool,
    last: bool,
) -> Vec<Text> {
    let mut line = Text::default();
    line.append(cursor_mark(here), Style::PLAIN);
    line.append(Box::BAR, Style::PLAIN);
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
        line.append(&" ".repeat(cell_width.saturating_sub(filled)), Style::PLAIN);
        line.append(Box::BAR, Style::PLAIN);
    }
    let under = if last {
        statement_rule(Box::BOTTOM_LEFT, Box::BOTTOM_TEE, Box::BOTTOM_RIGHT)
    } else {
        statement_rule(Box::LEFT_TEE, Box::CROSS, Box::RIGHT_TEE)
    };
    if first {
        vec![
            statement_rule(Box::TOP_LEFT, Box::TOP_TEE, Box::TOP_RIGHT),
            line,
            under,
        ]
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
    let mut line = Text::default();
    line.append(cursor_mark(here), Style::PLAIN);
    line.append(
        &ljust(&row.drawn_label(false), label_width),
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

fn table_row_line(
    row: &Field,
    looks: &Looks<'_>,
    here: bool,
    label_width: usize,
    widths: &[usize],
) -> Text {
    let mut line = Text::default();
    line.append(cursor_mark(here), Style::PLAIN);
    let label_style = if here { Style::BOLD } else { Style::PLAIN };
    line.append(
        &crate::text::padded(&row.drawn_label(false), label_width),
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
fn picker_suffix() -> String {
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
    let cells = Box::RULE.repeat(STRIP_CELL_WIDTH);
    let edge = |left: &str, tee: &str, right: &str| {
        let joined = vec![cells.clone(); shown].join(tee);
        Text::styled(
            &format!(
                "{STRIP_PAD}{left}{}{tee}{joined}{right}",
                Box::RULE.repeat(STRIP_LABEL_WIDTH)
            ),
            Style::DIM,
        )
    };
    let top = edge(Box::TOP_LEFT, Box::TOP_TEE, Box::TOP_RIGHT);
    let rule = edge(Box::LEFT_TEE, Box::CROSS, Box::RIGHT_TEE);
    let bottom = edge(Box::BOTTOM_LEFT, Box::BOTTOM_TEE, Box::BOTTOM_RIGHT);
    let mut numbers = Text::plain(STRIP_PAD);
    numbers.append(
        &format!(
            "{}{}",
            Box::BAR,
            ljust(&padded(labels::MSG_DRAW_STRIP_SLOT_ROW), STRIP_LABEL_WIDTH)
        ),
        Style::DIM,
    );
    let mark = cursor_mark(here);
    let mut values = Text::plain(&format!(
        "{mark}{}",
        &STRIP_PAD[cell_width(mark).min(STRIP_PAD.len())..]
    ));
    values.append(
        &format!(
            "{}{}",
            Box::BAR,
            ljust(&padded(labels::MSG_DRAW_STRIP_VALUE_ROW), STRIP_LABEL_WIDTH)
        ),
        Style::DIM,
    );
    for (place, slot) in strip.cells.iter().enumerate().skip(first).take(shown) {
        numbers.append(Box::BAR, Style::DIM);
        numbers.append(&slot_text(&(place + 1).to_string()), Style::DIM);
        values.append(Box::BAR, Style::DIM);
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
    numbers.append(Box::BAR, Style::DIM);
    values.append(Box::BAR, Style::DIM);
    vec![Text::default(), top, numbers, rule, values, bottom]
}

/// The three lines of a row of boxed buttons, each its key's name and its name, the one at selected double-lined.
pub fn button_row(buttons: &[(String, String)], selected: Option<usize>) -> Vec<Text> {
    let mut lines = vec![Text::default(), Text::default(), Text::default()];
    for (place, (key_name, label)) in buttons.iter().enumerate() {
        let double = Some(place) == selected;
        let (top_left, top_right, bottom_left, bottom_right, rule, bar) = if double {
            (
                Box::DOUBLE_TOP_LEFT,
                Box::DOUBLE_TOP_RIGHT,
                Box::DOUBLE_BOTTOM_LEFT,
                Box::DOUBLE_BOTTOM_RIGHT,
                Box::DOUBLE_RULE,
                Box::DOUBLE_BAR,
            )
        } else {
            (
                Box::TOP_LEFT,
                Box::TOP_RIGHT,
                Box::BOTTOM_LEFT,
                Box::BOTTOM_RIGHT,
                Box::RULE,
                Box::BAR,
            )
        };
        let key = if key_name.is_empty() {
            String::new()
        } else {
            padded(key_name)
        };
        let key_length = cell_width(&key);
        let inner = 1 + key_length + usize::from(!key.is_empty()) + cell_width(label) + 1;
        if place > 0 {
            for line in &mut lines {
                line.append(SPACE, Style::PLAIN);
            }
        }
        lines[0].append(
            &format!("{top_left}{}{top_right}", rule.repeat(inner)),
            Style::PLAIN,
        );
        lines[1].append(&format!("{bar} "), Style::PLAIN);
        if !key.is_empty() {
            lines[1].append(&key, Style::REVERSE);
            lines[1].append(SPACE, Style::PLAIN);
        }
        lines[1].append(label, if double { Style::BOLD } else { Style::PLAIN });
        lines[1].append(&format!(" {bar}"), Style::PLAIN);
        lines[BOTTOM_LINE].append(
            &format!("{bottom_left}{}{bottom_right}", rule.repeat(inner)),
            Style::PLAIN,
        );
    }
    lines
}

pub fn inner_width(width: usize) -> usize {
    width.saturating_sub(SIDES + INSET.len() * SIDES)
}

/// How many of a tab box's rows are shown, where the box is taller than the space it is drawn in, and which comes first:
/// the box shows that many rows of its tab, scrolled so that the cursor's row is among them, its bottom edge always
/// drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxWindow {
    pub most_rows: usize,
    pub first_row: usize,
}

/// The rows inside a tab box, the tallest tab's, so that changing tab never moves what is under the box.
pub fn box_rows(looks: &Looks<'_>, tab_box: &TabBox, width: usize) -> usize {
    let inner = inner_width(width);
    tab_box
        .tabs
        .iter()
        .map(|tab| tab_contents(looks, tab, inner, None).lines.len())
        .max()
        .unwrap_or(0)
        + SPACE_UNDER
}

/// The lines a tab box draws over and under its rows: the row of tabs and the bottom edge.
pub const BOX_FRAME_LINES: usize = TAB_ROW_LINES + 1;

/// How a tab box is drawn: the tab chosen; where the cursor is, ON_TAB_ROW, the place of the field it is on among the
/// chosen tab's, or None outside the box; the box's width; and a window, where given, showing only its most rows,
/// scrolled to keep the cursor's row in sight.
pub struct BoxView {
    pub chosen: usize,
    pub cursor: Option<i64>,
    pub width: usize,
    pub window: Option<BoxWindow>,
}

/// A tab box drawn: its lines, the place among them of the line the cursor is on, and the first of its rows shown.
pub struct DrawnBox {
    pub lines: Vec<Text>,
    pub cursor_line: Option<usize>,
    pub first_row: usize,
}

/// A tab box drawn as a view of it says.
pub fn drawn_tab_box(looks: &Looks<'_>, tab_box: &TabBox, view: &BoxView) -> DrawnBox {
    let BoxView {
        chosen,
        cursor,
        width,
        window,
    } = *view;
    let inner = inner_width(width);
    let height = box_rows(looks, tab_box, width);
    let Contents {
        mut lines,
        selected,
        hidden,
        said,
    } = tab_contents(looks, &tab_box.tabs[chosen], inner, cursor);
    if tab_box.tabs[chosen].not_ready {
        // A tab that does nothing now, such as the MIDI tab of a built-in instrument, is dim inside as well as by its name.
        dimmed(&mut lines);
    }
    while lines.len() < height {
        lines.push(Text::default());
    }
    let (shown, first_row) = windowed_rows(lines, selected, window);
    let mut result = boxed_tabs(
        &tab_box.tabs,
        chosen,
        width,
        cursor == Some(ON_TAB_ROW),
        &shown,
    );
    // The columns hidden at either side are counted in the bottom edge, and what the cursor's row does is said there, so
    // that neither takes a row of its own.
    if hidden.any() || said.is_some() {
        result.pop();
        result.push(bottom_edge_saying(said.as_deref(), hidden, width));
    }
    let cursor_line = if cursor == Some(ON_TAB_ROW) {
        Some(NAME_LINE)
    } else {
        selected.map(|line| TAB_ROW_LINES + line - first_row)
    };
    DrawnBox {
        lines: result,
        cursor_line,
        first_row,
    }
}

/// Lines drawn dim from end to end.
fn dimmed(lines: &mut [Text]) {
    for line in lines {
        let end = line.len();
        line.stylize(Style::DIM, 0, end);
    }
}

/// A box's rows cut to a window, where given and smaller than they are: from the window's first row, moved on as little
/// as keeps the selected row in sight; and the first row shown.
fn windowed_rows(
    lines: Vec<Text>,
    selected: Option<usize>,
    window: Option<BoxWindow>,
) -> (Vec<Text>, usize) {
    let Some(window) = window.filter(|window| window.most_rows < lines.len()) else {
        return (lines, 0);
    };
    let start = window.first_row.min(lines.len() - window.most_rows);
    let followed = Window {
        count: lines.len(),
        room: window.most_rows,
        start,
        important: selected.unwrap_or(start),
    };
    let shown = followed.shown(Follow::LeastScroll);
    let first = shown.start;
    let rows = lines.into_iter().skip(first).take(shown.len()).collect();
    (rows, first)
}

/// A row of tabs over a box of a width holding lines, the chosen tab open into the box.
pub fn boxed_tabs(
    tabs: &[Tab],
    chosen: usize,
    width: usize,
    here: bool,
    lines: &[Text],
) -> Vec<Text> {
    let inner = inner_width(width);
    let mut result = tab_row(tabs, chosen, width, here);
    for line in lines {
        let mut boxed = Text::plain(&format!("{}{INSET}", Box::BAR));
        let shown = line.slice_cells(inner);
        let used = shown.cell_len();
        boxed.append_text(&shown);
        boxed.append(
            &format!("{}{INSET}{}", SPACE.repeat(inner - used), Box::BAR),
            Style::PLAIN,
        );
        result.push(boxed);
    }
    result.push(Text::plain(&format!(
        "{}{}{}",
        Box::BOTTOM_LEFT,
        Box::RULE.repeat(width - SIDES),
        Box::BOTTOM_RIGHT
    )));
    result
}

/// Which band of a tab a column stands in, and its place in the band.
#[derive(Clone, Copy)]
struct SpotPlace {
    band: i64,
    column: i64,
}

/// Where each of a column's fields is drawn, in a box with so much room inside, and the fields beside them in the
/// place after the column's own.
fn column_spots(column: &TabColumn, looks: &Looks<'_>, inner: usize, at: SpotPlace) -> Vec<Spot> {
    let mut spots = Vec::new();
    let mut line = usize::from(column.boxed) + usize::from(column.heading.is_some());
    let mut lines = Vec::new();
    let place = FieldPlace {
        here: false,
        label_width: 0,
        width: inner,
    };
    for field in &column.fields {
        lines.push(line);
        spots.push(Spot {
            band: at.band,
            column: at.column,
            line: (line + field.selected_line()) as i64,
        });
        line += field_lines(field, looks, place).len();
    }
    if column.fields_beside().next().is_none() {
        return spots;
    }
    for beside in column.beside.iter().filter(|beside| beside.field.is_some()) {
        spots.push(Spot {
            band: at.band,
            column: at.column + 1,
            line: lines.get(beside.of).copied().unwrap_or(line) as i64,
        });
    }
    spots
}

/// Where each of a tab's fields is drawn in a box of a width.
pub fn spots_of(looks: &Looks<'_>, tab: &Tab, width: usize) -> Vec<Spot> {
    let inner = inner_width(width);
    let mut spots: Vec<Spot> = (0..tab.top.len())
        .map(|place| Spot {
            band: TOP_BAND,
            column: 0,
            line: place as i64,
        })
        .collect();
    let drawn = drawn_columns(looks, tab, inner, None);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    for (band_place, band) in bands_of(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        // A column with fields beside its own takes two places in its band, so that Left and Right reach them.
        let mut column_place = 0i64;
        for place in band {
            let column = &tab.columns[place];
            let at = SpotPlace {
                band: band_place as i64,
                column: column_place,
            };
            spots.extend(column_spots(column, looks, inner, at));
            column_place += 1 + i64::from(column.fields_beside().next().is_some());
        }
    }
    spots
}

/// A tab's lines inside its box, the line the cursor is on among them, how many columns are hidden at either side, and
/// what the row under the cursor says it does, where it says.
struct Contents {
    lines: Vec<Text>,
    selected: Option<usize>,
    hidden: Hidden,
    said: Option<String>,
}

/// How many columns of a row too wide for its box are hidden at its left and at its right.
#[derive(Clone, Copy, Default)]
struct Hidden {
    left: usize,
    right: usize,
}

impl Hidden {
    /// Whether any column is hidden.
    fn any(self) -> bool {
        self.left > 0 || self.right > 0
    }
}

fn tab_contents(looks: &Looks<'_>, tab: &Tab, inner: usize, cursor: Option<i64>) -> Contents {
    let mut lines = vec![Text::default()];
    let mut selected = None;
    let top_width = tab
        .top
        .iter()
        .map(|field| cell_width(&field.drawn_label((looks.open)(field))))
        .max()
        .unwrap_or(0)
        + COLUMN_GAP.len();
    for (place, field) in tab.top.iter().enumerate() {
        let here = cursor == Some(place as i64);
        if here {
            selected = Some(lines.len() + field.selected_line());
        }
        let place = FieldPlace {
            here,
            label_width: top_width,
            width: inner,
        };
        lines.extend(field_lines(field, looks, place));
    }
    if !tab.top.is_empty() && !tab.columns.is_empty() {
        lines.push(Text::default());
    }
    let after_top = cursor
        .filter(|place| *place >= tab.top.len() as i64)
        .map(|place| place - tab.top.len() as i64);
    let (bands, band_selected, hidden) = bands(looks, tab, inner, after_top);
    if let Some(line) = band_selected {
        selected = Some(lines.len() + line);
    }
    lines.extend(bands);
    // A row that says what it does says it in the box's bottom edge while the cursor is on it, taking no row.
    let said = cursor
        .and_then(|place| tab.every_field().get(place as usize).copied())
        .and_then(|field| field.remark.clone());
    if !tab.remarks.is_empty() {
        lines.push(Text::default());
        for remark in tab.remarks.iter().take(MOST_REMARKS) {
            lines.push(Text::styled(remark, Style::DIM));
        }
    }
    Contents {
        lines,
        selected,
        hidden,
        said,
    }
}

fn bands(
    looks: &Looks<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<i64>,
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
        let widths: Vec<usize> = parts
            .iter()
            .map(|(column, _)| column_width(column))
            .collect();
        let height = parts
            .iter()
            .map(|(column, _)| column.len())
            .max()
            .unwrap_or(0);
        let start = lines.len();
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
        for (_, column_selected) in &parts {
            if let Some(line) = column_selected {
                selected = Some(start + line);
            }
        }
    }
    (lines, selected, hidden)
}

fn drawn_columns(
    looks: &Looks<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<i64>,
) -> Vec<(Vec<Text>, Option<usize>)> {
    let mut drawn = Vec::new();
    let mut first = 0i64;
    for column in &tab.columns {
        let count = column.field_count() as i64;
        let within = cursor
            .filter(|place| first <= *place && *place < first + count)
            .map(|place| (place - first) as usize);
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

fn in_a_box(
    lines: &[Text],
    selected: Option<usize>,
    width: usize,
    height: usize,
) -> (Vec<Text>, Option<usize>) {
    let edge = Box::RULE.repeat(width + INSET.len() * SIDES);
    let mut boxed = vec![Text::styled(
        &format!("{}{edge}{}", Box::TOP_LEFT, Box::TOP_RIGHT),
        Style::DIM,
    )];
    for row in 0..height {
        // The bar alone is dim: a line made styled would dim everything appended to it, the fields in the box too.
        let mut line = Text::default();
        line.append(&format!("{}{INSET}", Box::BAR), Style::DIM);
        let part = lines.get(row).cloned().unwrap_or_default();
        let used = part.cell_len();
        line.append_text(&part);
        line.append(
            &format!("{}{INSET}", SPACE.repeat(width - used)),
            Style::PLAIN,
        );
        line.append(Box::BAR, Style::DIM);
        boxed.push(line);
    }
    boxed.push(Text::styled(
        &format!("{}{edge}{}", Box::BOTTOM_LEFT, Box::BOTTOM_RIGHT),
        Style::DIM,
    ));
    (boxed, selected.map(|line| line + 1))
}

fn footer_columns(tab: &Tab) -> Vec<usize> {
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

/// A tab box's bottom edge of a width, saying in dim text along the rule what the cursor's row does, or else how many
/// columns are hidden at the left, and how many at the right: `└─ ◀ 1 more ───── 3 more ▶ ─┘`.
fn bottom_edge_saying(said: Option<&str>, hidden: Hidden, width: usize) -> Text {
    let counted = |count: usize, template: &str| {
        if count > 0 {
            format!(
                "{SPACE}{}{SPACE}",
                named(template, &[(fill::COUNT, count.into())])
            )
        } else {
            String::new()
        }
    };
    let left = match said {
        Some(said) => format!("{SPACE}{said}{SPACE}"),
        None => counted(hidden.left, marks::MSG_HIDDEN_LEFT),
    };
    let right = counted(hidden.right, marks::MSG_HIDDEN_RIGHT);
    let rule_lead = Box::RULE;
    let rule_tail = Box::RULE;
    let used = SIDES
        + cell_width(rule_lead)
        + cell_width(&left)
        + cell_width(&right)
        + cell_width(rule_tail);
    let middle = Box::RULE.repeat(width.saturating_sub(used));
    let mut edge = Text::plain(&format!("{}{rule_lead}", Box::BOTTOM_LEFT));
    edge.append(&left, Style::DIM);
    edge.append(&middle, Style::PLAIN);
    edge.append(&right, Style::DIM);
    edge.append(&format!("{rule_tail}{}", Box::BOTTOM_RIGHT), Style::PLAIN);
    edge
}

fn band_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + COLUMN_GAP.len() * widths.len().saturating_sub(1)
}

/// The bands a tab's columns stand in: every column in one row, then each footer in a row of its own under it.
fn bands_of(widths: &[usize], footers: &[usize]) -> Vec<Vec<usize>> {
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
    looks: &Looks<'_>,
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
    let label_width = column
        .fields
        .iter()
        .map(|field| cell_width(&field.drawn_label((looks.open)(field))))
        .max()
        .unwrap_or(0)
        + cell_width(gap);
    let mut lines = Vec::new();
    if let Some(heading) = &column.heading {
        lines.push(Text::styled(&format!("{INDENT}{heading}"), Style::BOLD));
    }
    let mut selected = None;
    let mut starts = Vec::new();
    for (place, field) in column.fields.iter().enumerate() {
        let here = cursor == Some(place);
        if here {
            selected = Some(lines.len() + field.selected_line());
        }
        starts.push(lines.len());
        let place = FieldPlace {
            here,
            label_width,
            width: inner,
        };
        lines.extend(field_lines(field, looks, place));
    }
    if !column.beside.is_empty() {
        let beside_cursor = cursor.and_then(|place| place.checked_sub(column.fields.len()));
        let drawn = DrawnColumn {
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
    let shown = match &field.kind {
        crate::forms::nodes::Kind::Choice {
            names: Some(names), ..
        } => names.iter().map(|name| cell_width(name)).max(),
        _ => None,
    };
    let mark = if field.enter_what == legends::What::CHOOSE {
        cell_width(marks::MSG_PICKER_MARK)
    } else {
        0
    };
    cell_width(&padded("")) + shown.unwrap_or(0).max(cell_width(field.value())) + mark
}

/// A column's drawn lines, and the line each of its fields starts on.
struct DrawnColumn<'a> {
    lines: &'a mut [Text],
    starts: &'a [usize],
}

/// The fields beside a column's own drawn onto the lines of the fields they stand beside, in a column of their own past
/// the widest the fields they stand beside can be: each its label and value, or its label over a dash where it has no field.
/// Gives the line the cursor is on where it is on one of them.
fn beside_lines(
    column: &TabColumn,
    drawn: DrawnColumn<'_>,
    label_width: usize,
    cursor: Option<usize>,
) -> Option<usize> {
    let DrawnColumn { lines, starts } = drawn;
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
        line.append(cursor_mark(here), Style::PLAIN);
        let label_style = if here { Style::BOLD } else { Style::PLAIN };
        match &beside.field {
            Some(field) => {
                line.append(&ljust(&beside.label, beside_label), label_style);
                line.append(&padded(field.value()), Style::PLAIN);
                if here {
                    selected = Some(starts[beside.of]);
                }
                stopping += 1;
            }
            None => {
                line.append(&ljust(&beside.label, beside_label), Style::DIM);
                line.append(
                    &format!("{:^value_width$}", marks::MSG_NOTHING_BESIDE),
                    Style::DIM,
                );
            }
        }
    }
    selected
}

fn column_width(lines: &[Text]) -> usize {
    lines.iter().map(Text::cell_len).max().unwrap_or(0)
}

fn tab_row(tabs: &[Tab], chosen: usize, width: usize, here: bool) -> Vec<Text> {
    let (names, shown_chosen) = tabs_shown(tabs, chosen, width);
    let widths: Vec<usize> = names
        .iter()
        .map(|(name, _)| cell_width(&padded(name)))
        .collect();
    let tops = format!(
        "{}{}{}",
        Box::TOP_LEFT,
        widths
            .iter()
            .map(|each| Box::RULE.repeat(*each))
            .collect::<Vec<_>>()
            .join(Box::TOP_TEE),
        Box::TOP_RIGHT
    );
    let mut middle = Text::plain(Box::BAR);
    for (place, (name, dim)) in names.iter().enumerate() {
        let mut style = Style::PLAIN.to_string();
        if place == shown_chosen {
            style = if here { Style::REVERSE } else { Style::BOLD }.to_string();
        }
        if *dim {
            style = format!("{style} {}", Style::DIM).trim().to_string();
        }
        middle.append(&padded(name), &style);
        middle.append(Box::BAR, Style::PLAIN);
    }
    vec![
        Text::plain(&tops),
        middle,
        Text::plain(&top_edge(&widths, shown_chosen, width)),
    ]
}

fn top_edge(widths: &[usize], chosen: usize, width: usize) -> String {
    let mut right_edge = 0;
    let mut edges = vec![right_edge];
    for each in widths {
        right_edge += each + 1;
        edges.push(right_edge);
    }
    let mut cells: Vec<&str> = vec![Box::RULE; width.max(right_edge + 1)];
    for (place, each) in widths.iter().enumerate() {
        if place == chosen {
            for cell in cells.iter_mut().skip(edges[place] + 1).take(*each) {
                *cell = SPACE;
            }
        }
    }
    let last = edges.len() - 1;
    for (place, column) in edges.iter().enumerate() {
        cells[*column] = joint(place, chosen, last, *column + 1 == width);
    }
    if right_edge + 1 < width {
        cells[width - 1] = Box::TOP_RIGHT;
    }
    cells.concat()
}

fn joint(place: usize, chosen: usize, last: usize, at_right: bool) -> &'static str {
    if place == 0 {
        return if chosen == 0 { Box::BAR } else { Box::LEFT_TEE };
    }
    if place == last && at_right {
        return if chosen + 1 == last {
            Box::BAR
        } else {
            Box::RIGHT_TEE
        };
    }
    if chosen + 1 == place {
        return Box::BOTTOM_LEFT;
    }
    if chosen == place {
        return Box::BOTTOM_RIGHT;
    }
    Box::BOTTOM_TEE
}

fn tabs_shown(tabs: &[Tab], chosen: usize, width: usize) -> (Vec<(String, bool)>, usize) {
    let names: Vec<(String, bool)> = tabs
        .iter()
        .map(|tab| (tab.shown_name(), tab.is_dim()))
        .collect();
    let row_width = |first: usize, last: usize| {
        let mut total = 1 + names[first..=last]
            .iter()
            .map(|(name, _)| cell_width(&padded(name)) + 1)
            .sum::<usize>();
        if first > 0 {
            total += cell_width(&padded(marks::MSG_TABS_HIDDEN_BEFORE)) + 1;
        }
        if last + 1 < names.len() {
            total += cell_width(&padded(marks::MSG_TABS_HIDDEN_AFTER)) + 1;
        }
        total
    };
    let (mut first, mut last) = (chosen, chosen);
    loop {
        let mut grown = false;
        if last + 1 < names.len() && row_width(first, last + 1) <= width {
            last += 1;
            grown = true;
        }
        if first > 0 && row_width(first - 1, last) <= width {
            first -= 1;
            grown = true;
        }
        if !grown {
            break;
        }
    }
    let mut shown: Vec<(String, bool)> = names[first..=last].to_vec();
    let mut shown_chosen = chosen - first;
    if first > 0 {
        shown.insert(0, (marks::MSG_TABS_HIDDEN_BEFORE.to_string(), false));
        shown_chosen += 1;
    }
    if last + 1 < names.len() {
        shown.push((marks::MSG_TABS_HIDDEN_AFTER.to_string(), false));
    }
    (shown, shown_chosen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::tab_box::TabColumn;

    /// A tab box of many fields, each a toggle named by its number.
    fn tall_box(fields: usize) -> TabBox {
        let toggles = (0..fields)
            .map(|place| Field::toggle(place, &format!("Field {place}"), false))
            .collect();
        let label = "Many";
        TabBox {
            label: label.to_string(),
            tabs: vec![Tab::new(label, vec![TabColumn::new(None, toggles)])],
        }
    }

    /// A tab box cut to fit its page keeps its bottom edge, shows only as many rows as it is given, and scrolls to keep
    /// the cursor's field in sight, whichever field the cursor is on.
    #[test]
    fn a_box_cut_to_fit_keeps_its_bottom_edge_and_the_cursor_in_sight() {
        let (fields, most_rows, wide) = (20, 5, 80);
        let tab_box = tall_box(fields);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let mut first_row = 0;
        for field in 0..fields {
            let window = BoxWindow {
                most_rows,
                first_row,
            };
            let view = BoxView {
                chosen: 0,
                cursor: Some(field as i64),
                width: wide,
                window: Some(window),
            };
            let drawn = drawn_tab_box(&looks, &tab_box, &view);
            let lines = drawn.lines;
            assert_eq!(lines.len(), BOX_FRAME_LINES + most_rows, "field {field}");
            let bottom = lines.last().expect("a bottom edge").text();
            assert!(
                bottom.starts_with(Box::BOTTOM_LEFT) && bottom.ends_with(Box::BOTTOM_RIGHT),
                "field {field}: {bottom}"
            );
            let line = drawn.cursor_line.expect("the cursor's line");
            assert!(
                lines[line].text().contains(&format!("Field {field}")),
                "field {field} is in sight"
            );
            first_row = drawn.first_row;
        }
    }

    /// A box with room for all its rows is drawn whole.
    #[test]
    fn a_box_with_room_is_drawn_whole() {
        let (fields, wide) = (4, 80);
        let tab_box = tall_box(fields);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let whole = box_rows(&looks, &tab_box, wide);
        let window = BoxWindow {
            most_rows: whole + 1,
            first_row: 0,
        };
        let view = BoxView {
            chosen: 0,
            cursor: None,
            width: wide,
            window: Some(window),
        };
        let drawn = drawn_tab_box(&looks, &tab_box, &view);
        assert_eq!(drawn.lines.len(), BOX_FRAME_LINES + whole);
        assert_eq!(drawn.first_row, 0);
    }

    /// A boxed column dims its box alone: the fields inside are drawn as any field is, never greyed out with the edges.
    #[test]
    fn a_boxed_column_dims_its_edges_but_not_its_fields() {
        let label = "LFO 1";
        let mut column = TabColumn::new(None, vec![Field::toggle(1, label, false)]);
        column.boxed = true;
        let tab = Tab::new("LFOs", vec![column]);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let wide = 80;
        let drawn = drawn_columns(&looks, &tab, wide, None);
        let line = drawn[0]
            .0
            .iter()
            .find(|line| line.text().contains(label))
            .expect("the field's line");
        let dimmed = |segment: &crate::text::Segment| {
            segment.style.is_on(file_format::ChordSymbol::DIMINISHED)
        };
        let segments = line.segments();
        assert!(
            segments
                .iter()
                .filter(|segment| segment.text.contains(label))
                .all(|segment| !dimmed(segment)),
            "the label is not dim"
        );
        assert!(
            segments
                .iter()
                .any(|segment| segment.text.contains(Box::BAR) && dimmed(segment)),
            "the box's bar is"
        );
    }

    /// A table's column is as wide as its heading or its widest value, a picker's with room for its mark, every value
    /// counted whichever one a cell shows now.
    #[test]
    fn a_table_column_is_as_wide_as_its_widest_value_or_heading() {
        let (wide, narrow) = ("a long value", "x");
        let heading = "Heading of a column";
        let widths = table_widths(&[
            TableColumn {
                heading: narrow,
                values: vec![wide.to_string(), narrow.to_string()],
                picker: true,
            },
            TableColumn {
                heading,
                values: vec![narrow.to_string()],
                picker: false,
            },
        ]);
        assert_eq!(
            widths,
            [
                cell_width(wide) + cell_width(&picker_suffix()),
                cell_width(heading)
            ]
        );
    }

    /// The bottom edge saying what a row does keeps the box's width and corners, with the words along its rule, and
    /// with nothing to say or count it is the plain edge's width too.
    #[test]
    fn a_bottom_edge_saying_what_a_row_does_keeps_its_width_and_corners() {
        let width = 40;
        let said = "Mod 1 to Osc / Pitch";
        let hidden_at_right = 3;
        let hidden = Hidden {
            left: 0,
            right: hidden_at_right,
        };
        for (words, hidden) in [
            (Some(said), Hidden::default()),
            (None, hidden),
            (Some(said), hidden),
        ] {
            let edge = bottom_edge_saying(words, hidden, width).text();
            assert_eq!(cell_width(&edge), width, "{edge}");
            assert!(
                edge.starts_with(Box::BOTTOM_LEFT) && edge.ends_with(Box::BOTTOM_RIGHT),
                "{edge}"
            );
            if let Some(words) = words {
                assert!(edge.contains(words), "{edge}");
            }
        }
    }
}
