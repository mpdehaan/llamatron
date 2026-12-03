// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the notes in Scene View.

use llamatron_names::characters::SPACE;

use crate::screen::style::Style;
use crate::screen::text::Text;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

const CELLS_AFTER_MIDDLE_WITH_GAP: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Every,
    First,
}

/// One column of a row, before zoom. `ends` is true if a note ends here. `shared` is true if notes
/// of several tracks sound here.
pub struct DrawnColumn {
    pub character: char,
    pub style: Option<Style>,
    pub ends: bool,
    pub shared: bool,
    pub fill: Fill,
}

pub struct RollLine {
    pub label: Text,
    pub columns: Vec<DrawnColumn>,
}

/// `zoom` is how many cells a column takes.
pub struct SceneRoll {
    pub lines: Vec<RollLine>,
    pub zoom: usize,
    pub cursor: Option<(usize, usize)>,
}

impl SceneRoll {
    fn draw_column(&self, line: &mut Text, column: &DrawnColumn) {
        let has_gap = column.ends && self.zoom > 1;
        let middle = (self.zoom
            - if has_gap {
                CELLS_AFTER_MIDDLE_WITH_GAP
            } else {
                1
            })
            / 2;
        let plain = style_of(Role::Plain);
        for cell in 0..self.zoom {
            if has_gap && cell == self.zoom - 1 {
                line.append(&SPACE.to_string(), plain);
                continue;
            }
            let is_after_first = column.fill == Fill::First && cell > 0;
            let is_off_middle = column.shared && cell != middle;
            let character = if is_after_first || is_off_middle {
                SPACE
            } else {
                column.character
            };
            match &column.style {
                Some(style) => line.append_style(&character.to_string(), style.clone()),
                None => line.append(&character.to_string(), plain),
            };
        }
    }

    fn row_line(&self, row: &RollLine) -> Text {
        let mut line = row.label.clone();
        for column in &row.columns {
            self.draw_column(&mut line, column);
        }
        line
    }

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
            map.mark_cursor(area);
        }
        self.lines.iter().map(|row| self.row_line(row)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(character: char, fill: Fill, ends: bool) -> DrawnColumn {
        DrawnColumn {
            character,
            style: None,
            ends,
            shared: false,
            fill,
        }
    }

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
        let cell = map.cursor().expect("the cursor's cell is reported");
        assert_eq!(cell.left, label.len() + cursor_column * zoom);
        assert_eq!(roll.measure(0).width, lines[0].cell_len());
    }
}
