// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the main screen's grid of buttons and the bar of keys under it.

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

pub const COLUMNS: usize = 3;
const LAST_COLUMN: usize = COLUMNS - 1;
const GRID_WIDTH: usize = 80;
const CELL_GAP: usize = 1;
const EDGE_GAP: &str = " ";
const NAME_GAP: &str = " ";
const BORDERS: usize = 2;
const CELL_LINES: usize = 3;

pub struct KeyButton {
    pub key: String,
    pub name: String,
    pub count: Option<String>,
    pub edge: RichStyle,
    pub chosen: bool,
    pub span: usize,
}

pub struct BarKey {
    pub key: String,
    pub name: String,
    pub chosen: bool,
}

pub struct KeyGrid {
    pub rows: Vec<Vec<KeyButton>>,
    pub bar: Vec<Vec<BarKey>>,
    pub in_bar: bool,
}

#[derive(Clone, Copy)]
struct CellBox {
    left: usize,
    width: usize,
    chosen: bool,
}

fn column_widths() -> [usize; COLUMNS] {
    let available_width = GRID_WIDTH - CELL_GAP * (COLUMNS - 1);
    let other = available_width / COLUMNS;
    [available_width - other * (COLUMNS - 1), other, other]
}

fn column_lefts(widths: &[usize; COLUMNS]) -> [usize; COLUMNS] {
    let mut lefts = [0; COLUMNS];
    let mut left = 0;
    for (index, width) in widths.iter().enumerate() {
        lefts[index] = left;
        left += width + CELL_GAP;
    }
    lefts
}

fn draw_box(canvases: &mut [Canvas], cell: CellBox, style: &RichStyle) {
    let CellBox {
        left,
        width,
        chosen,
    } = cell;
    let frame = Frame::new(if chosen {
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

    fn draw_bar_column(&self, canvases: &mut [Canvas], column: usize, left: usize) {
        let labels: Vec<String> = self
            .bar
            .iter()
            .map(|row| padded(&row[column].key))
            .collect();
        let key_width = labels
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
            canvas.write(start + key_width, &text, style);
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
    use crate::testing::area_of;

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

    fn bar_key(name: &str) -> BarKey {
        BarKey {
            key: name.to_string(),
            name: name.to_string(),
            chosen: false,
        }
    }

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
        let wide = area_of(&map, 0).expect("the wide button is reported");
        assert_eq!(wide.size.width, size.width);
        let double_corner = Frame::new(Weight::Double).edge(Edge::Top, 0);
        let corner = double_corner.chars().next();
        assert_eq!(lines[0].char_at(0), corner);
    }
}
