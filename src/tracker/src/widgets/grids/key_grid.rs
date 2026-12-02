// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key grid widget: the main screen's block of buttons, rows of boxed buttons on three columns, each with its key,
//! the page it opens and the count of what that page holds, the chosen one double-lined; then a blank line and a bar of
//! keys in rows on the grid's own columns. It lays out the columns, draws every box and reports each button's area in the
//! map; the main screen says what each button shows.

use llamatron_names::characters;

use crate::screen::drawing::{padded, Canvas, Style};
use crate::screen::style::Style as RichStyle;
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// The grid's columns, its last, and how wide the whole grid is, its columns a cell apart.
pub const COLUMNS: usize = 3;
const LAST_COLUMN: usize = COLUMNS - 1;
const GRID_WIDTH: usize = 80;
const CELL_GAP: usize = 1;
/// The gap inside a box before its key, and between a key and its name.
const EDGE_GAP: &str = " ";
const NAME_GAP: &str = " ";
/// A box's two edges, and the lines a button's box takes: its top, its middle and its bottom.
const BORDERS: usize = 2;
const CELL_LINES: usize = 3;

/// A button of the grid: its key's label, what it opens, the count of what that holds, its box's style while it is not
/// chosen, whether it is chosen, and how many of the grid's columns it spans.
pub struct KeyButton {
    pub key: String,
    pub name: String,
    pub count: Option<String>,
    pub edge: RichStyle,
    pub chosen: bool,
    pub span: usize,
}

/// A key of the bar under the grid: its key's label, what it does, and whether it is chosen.
pub struct BarKey {
    pub key: String,
    pub name: String,
    pub chosen: bool,
}

/// The key grid: its rows of buttons, top to bottom, and the bar's rows of keys, a key for each column, with whether
/// the cursor is in the bar.
pub struct KeyGrid {
    pub rows: Vec<Vec<KeyButton>>,
    pub bar: Vec<Vec<BarKey>>,
    pub in_bar: bool,
}

/// Where a box stands: its left column, its width, and whether it is double-lined as the chosen one.
#[derive(Clone, Copy)]
struct CellBox {
    left: usize,
    width: usize,
    chosen: bool,
}

/// The columns' widths, the first taking what the even split leaves over.
fn column_widths() -> [usize; COLUMNS] {
    let room = GRID_WIDTH - CELL_GAP * (COLUMNS - 1);
    let other = room / COLUMNS;
    [room - other * (COLUMNS - 1), other, other]
}

/// Each column's left edge, the columns a cell apart.
fn column_lefts(widths: &[usize; COLUMNS]) -> [usize; COLUMNS] {
    let mut lefts = [0; COLUMNS];
    let mut left = 0;
    for (place, width) in widths.iter().enumerate() {
        lefts[place] = left;
        left += width + CELL_GAP;
    }
    lefts
}

/// A box: light, or double-lined where it is chosen.
fn draw_box(canvases: &mut [Canvas], cell: CellBox, style: &RichStyle) {
    let CellBox {
        left,
        width,
        chosen,
    } = cell;
    let frame = Frame::of(if chosen {
        Weight::Double
    } else {
        Weight::Light
    });
    let inner = width - BORDERS;
    let left = left as i64;
    let last = canvases.len() - 1;
    canvases[0].write_style(left, &frame.edge(Edge::Top, inner), style);
    canvases[last].write_style(left, &frame.edge(Edge::Bottom, inner), style);
    let bar = frame.bar();
    for canvas in &mut canvases[1..last] {
        canvas.write_style(left, bar, style);
        canvas.write_style(left + width as i64 - 1, bar, style);
    }
}

/// A button: its box, its key and name, and its count at the right where there is room.
fn draw_button(canvases: &mut [Canvas], button: &KeyButton, cell: CellBox) {
    let (edge, name_style) = if button.chosen {
        (
            RichStyle::parse(style_of(Role::ChosenEdge)),
            style_of(Role::Chosen),
        )
    } else {
        (button.edge.clone(), style_of(Role::Plain))
    };
    draw_box(canvases, cell, &edge);
    let middle = &mut canvases[1];
    let right = (cell.left + cell.width - 1) as i64;
    let label = padded(&button.key);
    let start = (cell.left + 1 + EDGE_GAP.len()) as i64;
    let label_length = cell_width(&label) as i64;
    middle.write(start, &label, Style::KEY);
    middle.write(
        start + label_length,
        &format!("{NAME_GAP}{}", button.name),
        name_style,
    );
    let Some(count) = &button.count else {
        return;
    };
    let name_end = start + label_length + NAME_GAP.len() as i64 + cell_width(&button.name) as i64;
    let length = cell_width(count) as i64;
    let column = (right - 1 - length).max((name_end + NAME_GAP.len() as i64).min(right - length));
    middle.write(column, count, style_of(Role::Plain));
}

impl KeyGrid {
    /// One row of buttons drawn from a line down, each button as wide as the columns it spans, its area reported by
    /// its place among all the grid's buttons.
    fn button_row(&self, row: &[KeyButton], top: usize, map: &mut Map) -> Vec<Text> {
        let widths = column_widths();
        let lefts = column_lefts(&widths);
        let total = lefts[LAST_COLUMN] + widths[LAST_COLUMN];
        let mut canvases: Vec<Canvas> = (0..CELL_LINES).map(|_| Canvas::new(total)).collect();
        let mut column = 0;
        for button in row {
            let last = column + button.span - 1;
            let cell = CellBox {
                left: lefts[column],
                width: lefts[last] + widths[last] - lefts[column],
                chosen: button.chosen,
            };
            draw_button(&mut canvases, button, cell);
            let area = Area {
                left: cell.left,
                top,
                size: Size {
                    width: cell.width,
                    height: CELL_LINES,
                },
            };
            map.add(map.spots().len(), area);
            column = last + 1;
        }
        canvases.iter().map(Canvas::text).collect()
    }

    /// The bar's lines: its box, and each column's keys, their names lined up after the column's widest key.
    fn bar_lines(&self) -> Vec<Text> {
        let widths = column_widths();
        let lefts = column_lefts(&widths);
        let total = lefts[LAST_COLUMN] + widths[LAST_COLUMN];
        let mut canvases: Vec<Canvas> = (0..self.bar.len() + BORDERS)
            .map(|_| Canvas::new(total))
            .collect();
        let edge = if self.in_bar {
            Role::ChosenEdge
        } else {
            Role::DimEdge
        };
        let cell = CellBox {
            left: 0,
            width: total,
            chosen: self.in_bar,
        };
        draw_box(&mut canvases, cell, &RichStyle::parse(style_of(edge)));
        for (column, column_left) in lefts.iter().enumerate() {
            self.draw_bar_column(&mut canvases, column, *column_left);
        }
        canvases.iter().map(Canvas::text).collect()
    }

    /// One column of the bar's keys, each on its own line inside the box.
    fn draw_bar_column(&self, canvases: &mut [Canvas], column: usize, left: usize) {
        let labels: Vec<String> = self
            .bar
            .iter()
            .map(|row| padded(&row[column].key))
            .collect();
        let key_room = labels
            .iter()
            .map(|label| cell_width(label))
            .max()
            .unwrap_or(0) as i64;
        let start = (left + 1 + EDGE_GAP.len()) as i64;
        for (line, (row, label)) in self.bar.iter().zip(&labels).enumerate() {
            let key = &row[column];
            let canvas = &mut canvases[1 + line];
            canvas.write(start, label, Style::KEY);
            let mut text = format!("{NAME_GAP}{}", key.name);
            let mut style = style_of(Role::Plain);
            if key.chosen {
                text.push(characters::SPACE);
                style = Style::REVERSE;
            }
            canvas.write(start + key_room, &text, style);
        }
    }
}

impl Widget for KeyGrid {
    fn measure(&self, _width: usize) -> Size {
        let widths = column_widths();
        let lefts = column_lefts(&widths);
        let blank_line = 1;
        Size {
            width: lefts[LAST_COLUMN] + widths[LAST_COLUMN],
            height: self.rows.len() * CELL_LINES + blank_line + self.bar.len() + BORDERS,
        }
    }

    /// The rows of buttons, a blank line, then the bar.
    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for row in &self.rows {
            let drawn = self.button_row(row, lines.len(), map);
            lines.extend(drawn);
        }
        lines.push(Text::default());
        lines.extend(self.bar_lines());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A button of made-up names spanning some columns.
    fn button(name: &str, span: usize, chosen: bool) -> KeyButton {
        KeyButton {
            key: name.to_string(),
            name: name.to_string(),
            count: None,
            edge: RichStyle::parse(style_of(Role::DimEdge)),
            chosen,
            span,
        }
    }

    /// A key of the bar of a made-up name.
    fn bar_key(name: &str) -> BarKey {
        BarKey {
            key: name.to_string(),
            name: name.to_string(),
            chosen: false,
        }
    }

    /// A grid of a wide chosen button over a row of three, and a bar of one row: it draws as many lines as it
    /// measures, the wide button as wide as the grid, and reports every button.
    #[test]
    fn the_grid_lays_out_its_buttons_and_reports_them() {
        let (chosen, not_chosen) = (true, false);
        let one_column = 1;
        let wide = "wide";
        let narrow = ["first", "second", "third"];
        let file_keys = ["open", "save", "quit"];
        let grid = KeyGrid {
            rows: vec![
                vec![button(wide, COLUMNS, chosen)],
                narrow
                    .iter()
                    .map(|name| button(name, one_column, not_chosen))
                    .collect(),
            ],
            bar: vec![file_keys.iter().map(|name| bar_key(name)).collect()],
            in_bar: false,
        };
        let mut map = Map::default();
        let lines = grid.draw(GRID_WIDTH, &mut map);
        let size = grid.measure(GRID_WIDTH);
        assert_eq!(size.height, lines.len());
        assert!(lines.iter().all(|line| line.cell_len() <= size.width));
        let buttons = 4;
        assert_eq!(map.spots().len(), buttons);
        let wide = map.area_of(0).expect("the wide button is reported");
        assert_eq!(wide.size.width, size.width);
        let double_corner = Frame::of(Weight::Double).edge(Edge::Top, 0);
        let corner = double_corner.chars().next();
        assert_eq!(lines[0].char_at(0), corner);
    }
}
