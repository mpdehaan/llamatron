// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene roll widget: Scene View's read-only roll, a row for each key or drum lane, its label then a column for each
//! sixteenth, each column drawn as wide as the zoom: a note's character across it, the last cell blank where a note
//! ends, one mark in the middle where tracks share it, and a bar's line in its first cell alone. It reports the cursor's
//! cell in the map; Scene View says what each column shows.

use llamatron_names::characters::SPACE;
use llamatron_names::units::HALVES;

use crate::style::Style;
use crate::text::Text;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// The id the cursor's cell is reported by in the map.
pub const CURSOR_CELL: usize = 0;
/// The cells a note's two ends take: its body and the blank that parts it from the next.
const NOTE_ENDS: usize = 2;

/// How much of a column a character fills: every cell of it, or its first alone, as a bar's line does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Every,
    First,
}

/// What one column of a row of the roll shows, before it is drawn a cell for each step of zoom.
pub struct DrawnColumn {
    /// The note's character, or the beat's.
    pub character: char,
    /// The column's style, where it has one of its own.
    pub style: Option<Style>,
    /// Whether a note ends in the column, so that its last cell is left blank to part it from the next.
    pub ends: bool,
    /// Whether notes of more than one track sound there, shown by one mark in the middle.
    pub shared: bool,
    pub fill: Fill,
}

/// One row of the roll: its label and its columns, left to right.
pub struct RollLine {
    pub label: Text,
    pub columns: Vec<DrawnColumn>,
}

/// The scene roll: its rows top to bottom, how many cells a column takes, and the cursor's row and column among them,
/// where it shows.
pub struct SceneRoll {
    pub lines: Vec<RollLine>,
    pub zoom: usize,
    pub cursor: Option<(usize, usize)>,
}

impl SceneRoll {
    /// One column drawn onto its row's line, a cell for each step of zoom.
    fn draw_column(&self, line: &mut Text, drawn: &DrawnColumn) {
        let parted = drawn.ends && self.zoom > 1;
        let middle = (self.zoom - if parted { NOTE_ENDS } else { 1 }) / HALVES;
        let plain = style_of(Role::Plain);
        for cell in 0..self.zoom {
            if parted && cell == self.zoom - 1 {
                line.append(&SPACE.to_string(), plain);
                continue;
            }
            let after_first = drawn.fill == Fill::First && cell > 0;
            let off_middle = drawn.shared && cell != middle;
            let shown = if after_first || off_middle {
                SPACE
            } else {
                drawn.character
            };
            match &drawn.style {
                Some(style) => line.append_style(&shown.to_string(), style.clone()),
                None => line.append(&shown.to_string(), plain),
            };
        }
    }

    /// One row's line: its label, then each column.
    fn row_line(&self, row: &RollLine) -> Text {
        let mut line = row.label.clone();
        for column in &row.columns {
            self.draw_column(&mut line, column);
        }
        line
    }

    /// Where the cursor's cell stands, after its row's label and the columns before it.
    fn cursor_cell(&self) -> Option<Area> {
        let (row, column) = self.cursor?;
        let label = self.lines.get(row)?.label.cell_len();
        Some(Area {
            left: label + column * self.zoom,
            top: row,
            size: Size {
                width: self.zoom,
                height: 1,
            },
        })
    }
}

impl Widget for SceneRoll {
    fn measure(&self, _width: usize) -> Size {
        let widest = self
            .lines
            .iter()
            .map(|row| self.row_line(row).cell_len())
            .max();
        Size {
            width: widest.unwrap_or(0),
            height: self.lines.len(),
        }
    }

    fn draw(&self, _width: usize, map: &mut Map) -> Vec<Text> {
        if let Some(area) = self.cursor_cell() {
            map.add(CURSOR_CELL, area);
        }
        self.lines.iter().map(|row| self.row_line(row)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A column showing a character, filling it as told, ending a note or not.
    fn column(character: char, fill: Fill, ends: bool) -> DrawnColumn {
        DrawnColumn {
            character,
            style: None,
            ends,
            shared: false,
            fill,
        }
    }

    /// At a zoom of three, a note that ends leaves its last cell blank, a bar's line stands in its first cell alone,
    /// and the cursor's cell is reported after the label.
    #[test]
    fn columns_draw_at_the_zoom_and_the_cursor_is_reported() {
        let (note, bar) = ('█', '┊');
        let (ending, going_on) = (true, false);
        let label = "C4 ";
        let zoom = 3;
        let cursor_column = 1;
        let roll = SceneRoll {
            lines: vec![RollLine {
                label: Text::plain(label),
                columns: vec![
                    column(note, Fill::Every, ending),
                    column(bar, Fill::First, going_on),
                ],
            }],
            zoom,
            cursor: Some((0, cursor_column)),
        };
        let mut map = Map::default();
        let lines = roll.draw(0, &mut map);
        let expected = format!("{label}{note}{note}{SPACE}{bar}{SPACE}{SPACE}");
        assert_eq!(lines[0].text(), expected);
        let cell = map
            .area_of(CURSOR_CELL)
            .expect("the cursor's cell is reported");
        assert_eq!(cell.left, label.len() + cursor_column * zoom);
        assert_eq!(roll.measure(0).width, lines[0].cell_len());
    }
}
