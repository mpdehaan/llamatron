// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A grid picker: choices laid out as a grid on pages, each column as wide as its widest cell on any page so that a page
//! changing never moves a column, each choice padded like a key's label and reversed under the cursor, each heading
//! bold, each gap blank, and every page drawn to the tallest page's height.

use crate::drawing::{fit, Style, SPACE};
use crate::forms::nodes::GridCell;
use crate::text::{cell_width, Text};

/// The spaces either side of a choice, as a key's label has them, and the room a column keeps past its widest cell.
const CHOICE_SPACES: usize = 2;
const CHOICE_ROOM: usize = 3;

/// A page of a grid picker: its name on the top line, or none where the grid is all one page, and its rows of cells.
pub type GridPage = (Option<String>, Vec<Vec<GridCell>>);

/// A grid of choices on pages: the choices' names, the pages, the page shown and the choice the cursor is on.
pub struct GridPicker<'a> {
    pub options: &'a [String],
    pub pages: &'a [GridPage],
    pub page: usize,
    pub current: usize,
}

impl GridPicker<'_> {
    /// The page's lines, made up to the tallest page's height.
    pub fn lines(&self) -> Vec<Text> {
        let sizes = self.column_widths();
        let (_, grid) = &self.pages[self.page];
        let mut lines: Vec<Text> = grid
            .iter()
            .map(|cells| self.grid_line(cells, &sizes))
            .collect();
        let tallest = self
            .pages
            .iter()
            .map(|(_, grid)| grid.len())
            .max()
            .unwrap_or(0);
        lines.resize(tallest.max(lines.len()), Text::default());
        lines
    }

    /// How wide a cell is: a choice's name, a heading's text, or nothing for a gap.
    fn cell_size(&self, cell: &GridCell) -> usize {
        match cell {
            GridCell::Choice(place) => cell_width(&self.options[*place]),
            GridCell::Heading(text) => cell_width(text),
            GridCell::Gap => 0,
        }
    }

    /// Each column's width: its widest cell on any page, and room past it.
    fn column_widths(&self) -> Vec<usize> {
        let mut sizes: Vec<usize> = Vec::new();
        for cells in self.pages.iter().flat_map(|(_, grid)| grid) {
            if sizes.len() < cells.len() {
                sizes.resize(cells.len(), 0);
            }
            for (column, cell) in cells.iter().enumerate() {
                sizes[column] = sizes[column].max(self.cell_size(cell));
            }
        }
        sizes.into_iter().map(|size| size + CHOICE_ROOM).collect()
    }

    /// One line of the grid: each choice padded like a key label, reversed under the cursor and out to its column's
    /// width, each heading bold in its column, and each gap blank across its column.
    fn grid_line(&self, cells: &[GridCell], sizes: &[usize]) -> Text {
        let mut line = Text::default();
        for (cell, size) in cells.iter().zip(sizes) {
            line.append_text(&self.cell_text(cell, *size));
        }
        line
    }

    /// One cell across its column's width.
    fn cell_text(&self, cell: &GridCell, size: usize) -> Text {
        match cell {
            GridCell::Gap => Text::styled(&SPACE.repeat(size), Style::PLAIN),
            GridCell::Heading(text) => {
                Text::styled(&fit(&format!("{SPACE}{text}"), size), Style::BOLD)
            }
            GridCell::Choice(place) => {
                let text = &self.options[*place];
                let style = if *place == self.current {
                    Style::REVERSE
                } else {
                    Style::PLAIN
                };
                // Appended to an empty text, so that the padding after the choice takes none of its style.
                let mut shown = Text::default();
                shown.append(&format!("{SPACE}{text}{SPACE}"), style);
                let room = size.saturating_sub(cell_width(text) + CHOICE_SPACES);
                shown.append(&SPACE.repeat(room), Style::PLAIN);
                shown
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_is_as_tall_as_the_tallest_and_its_columns_line_up() {
        let options: Vec<String> = ["C", "D", "E", "F#"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let third_choice = 2;
        let fourth_choice = 3;
        let heading = "sharp";
        let first = vec![vec![GridCell::Choice(0), GridCell::Choice(1)]];
        let second = vec![
            vec![GridCell::Choice(third_choice), GridCell::Gap],
            vec![
                GridCell::Choice(fourth_choice),
                GridCell::Heading(heading.to_string()),
            ],
        ];
        let pages = vec![(None, first), (None, second)];
        let picker = GridPicker {
            options: &options,
            pages: &pages,
            page: 0,
            current: 1,
        };
        let lines = picker.lines();
        let tallest = 2;
        assert_eq!(lines.len(), tallest);
        let other = GridPicker { page: 1, ..picker };
        let widths: Vec<usize> = other.lines().iter().map(Text::cell_len).collect();
        assert_eq!(widths[0], widths[1]);
    }
}
