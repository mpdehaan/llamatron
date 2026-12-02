// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A grid picker: choices laid out as a grid on pages, each column as wide as its widest cell on any page so that a page
//! changing never moves a column, each choice padded like a key's label and reversed under the cursor, each heading
//! bold, each gap blank, and every page drawn to the tallest page's height.

use crate::keybindings::GridPicker as GridKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, Step};
use crate::screen::drawing::{fit, Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::{Pressed, Widget};

/// One place of a grid picker: a choice by its place among the options, a column's heading, or a gap.
#[derive(Clone, Debug, PartialEq)]
pub enum GridCell {
    Choice(usize),
    Heading(String),
    Gap,
}

/// The spaces either side of a choice, as a key's label has them, and the room a column keeps past its widest cell.
const CHOICE_SPACES: usize = 2;
const CHOICE_ROOM: usize = 3;

/// A page of a grid picker: its name on the top line, or none where the grid is all one page, and its rows of cells.
#[derive(Clone, Debug, PartialEq)]
pub struct GridPage {
    pub name: Option<String>,
    pub rows: Vec<Vec<GridCell>>,
}

impl GridPage {
    /// A page with no name, as the one page of a grid that has no others.
    pub fn unnamed(rows: Vec<Vec<GridCell>>) -> GridPage {
        GridPage { name: None, rows }
    }

    pub fn named(name: &str, rows: Vec<Vec<GridCell>>) -> GridPage {
        GridPage {
            name: Some(name.to_string()),
            rows,
        }
    }
}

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
        let grid = &self.pages[self.page].rows;
        let mut lines: Vec<Text> = grid
            .iter()
            .map(|cells| self.grid_line(cells, &sizes))
            .collect();
        let tallest = self
            .pages
            .iter()
            .map(|page| page.rows.len())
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
        for cells in self.pages.iter().flat_map(|page| &page.rows) {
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

/// A grid of choices to pick one from, the widget every grid picker dialog holds: the choices' names, the pages, each
/// page's rows made as wide as its widest for moving about in, the page shown and the choice the cursor is on. It answers
/// the grid's keys itself: Up and Down keep to a column, Left and Right go to the next column across, landing on the
/// choice nearest the row the cursor was on, and off a page's edge to the next page, which Tab and Shift+Tab also turn.
pub struct GridChoices {
    pub options: Vec<String>,
    pub pages: Vec<GridPage>,
    page_cells: Vec<Vec<Vec<GridCell>>>,
    pub page: usize,
    pub current: usize,
}

impl GridChoices {
    /// A grid opened on a choice, on the first page that holds it.
    pub fn new(options: Vec<String>, pages: Vec<GridPage>, current: usize) -> GridChoices {
        let page_cells: Vec<Vec<Vec<GridCell>>> =
            pages.iter().map(|page| padded_grid(&page.rows)).collect();
        let page = page_cells
            .iter()
            .position(|cells| find_in(cells, current).is_some())
            .unwrap_or(0);
        GridChoices {
            options,
            pages,
            page_cells,
            page,
            current,
        }
    }

    /// The grid's lines for the current page, made up to the tallest page's height.
    pub fn lines(&self) -> Vec<Text> {
        let grid = GridPicker {
            options: &self.options,
            pages: &self.pages,
            page: self.page,
            current: self.current,
        };
        grid.lines()
    }

    fn cells(&self) -> &Vec<Vec<GridCell>> {
        &self.page_cells[self.page]
    }

    /// How many columns the current page has.
    fn width(&self) -> usize {
        self.cells().first().map_or(0, Vec::len)
    }

    /// The choice at a row and a column of the current page, or None for a heading, a gap or a place off the grid.
    fn option_at(&self, row: usize, column: usize) -> Option<usize> {
        match self.cells().get(row).and_then(|cells| cells.get(column)) {
            Some(GridCell::Choice(place)) => Some(*place),
            _ => None,
        }
    }

    /// The row and column the cursor's choice is at on the current page, the first place where it is not on it.
    fn where_now(&self) -> (usize, usize) {
        find_in(self.cells(), self.current).unwrap_or((0, 0))
    }

    /// The choice in a column nearest to a row, or None where the column has none.
    fn nearest(&self, row: usize, column: usize) -> Option<usize> {
        (0..self.cells().len())
            .filter(|other| self.option_at(*other, column).is_some())
            .min_by_key(|other| (other.abs_diff(row), *other))
            .and_then(|other| self.option_at(other, column))
    }

    /// Go to the next or previous page, landing near a row, starting from a column and moving inward when that column is
    /// empty.
    fn turn(&mut self, step: Step, row: usize, column: usize) {
        let count = self.pages.len() as i64;
        self.page = (self.page as i64 + step.offset()).rem_euclid(count) as usize;
        let width = self.width();
        if width == 0 {
            return;
        }
        let column = column.min(width - 1);
        let mut searched = vec![column];
        if column == 0 {
            searched.extend(1..width);
        } else {
            searched.extend((0..column).rev());
        }
        searched.extend(0..width);
        if let Some(found) = searched
            .into_iter()
            .find_map(|search| self.nearest(row, search))
        {
            self.current = found;
        }
    }

    /// Turn to the page a step away, where there is one, the cursor kept at its row and column where it can be.
    fn turn_page(&mut self, step: Step) {
        if self.has_page(step) {
            let (row, column) = self.where_now();
            self.turn(step, row, column);
        }
    }

    /// Whether a page a step away exists, the first and the last pages stopping Tab and Shift+Tab.
    fn has_page(&self, step: Step) -> bool {
        let turned = self.page as i64 + step.offset();
        turned >= 0 && turned < self.pages.len() as i64
    }

    /// Off the edge of a page goes to the edge of the next one across, but never from the last page round to the
    /// first.
    fn turn_off_the_edge(&mut self, step: Step, row: usize, width: usize) {
        if self.has_page(step) {
            let column = match step {
                Step::Forward => 0,
                Step::Back => width,
            };
            self.turn(step, row, column);
        }
    }

    /// Move the cursor by an arrow: Up and Down within a column or else to the nearest choice of any column, Left and Right
    /// to the next column across that has a choice, or off the page's edge to the next page.
    fn move_cursor(&mut self, key: &str) {
        let direction = arrow_direction(key);
        if direction.is_vertical() {
            self.move_up_or_down(direction.step());
        } else {
            self.move_across(direction.step());
        }
    }

    /// Up or Down to the nearest choice in the cursor's column, or else in any column.
    fn move_up_or_down(&mut self, step: Step) {
        let (row, column) = self.where_now();
        let width = self.width();
        let rows: Vec<usize> = match step {
            Step::Back => (0..row).rev().collect(),
            Step::Forward => (row + 1..self.cells().len()).collect(),
        };
        let mut columns = vec![column];
        columns.extend(0..width);
        for search in columns {
            if let Some(found) = rows.iter().find_map(|other| self.option_at(*other, search)) {
                self.current = found;
                return;
            }
        }
    }

    /// Left or Right to the next column across that has a choice, or off the page's edge to the next page.
    fn move_across(&mut self, step: Step) {
        let (row, column) = self.where_now();
        let width = self.width();
        for offset in 1..=width as i64 {
            let mut target = column as i64 + step.offset() * offset;
            if target < 0 || target >= width as i64 {
                if self.pages.len() > 1 {
                    self.turn_off_the_edge(step, row, width);
                    return;
                }
                target = target.rem_euclid(width as i64);
            }
            if let Some(found) = self.nearest(row, target as usize) {
                self.current = found;
                return;
            }
        }
    }
}

impl Widget for GridChoices {
    fn measure(&self, _width: usize) -> Size {
        let lines = self.lines();
        Size {
            width: lines.iter().map(Text::cell_len).max().unwrap_or(0),
            height: lines.len(),
        }
    }

    fn draw(&self, _width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines()
    }

    /// The arrows and ENTER, and Tab and Shift+Tab where the grid has pages.
    fn keys(&self) -> Vec<KeyItem> {
        let bind = |binding| KeyItem::of(&GridKeys::CLASS, binding);
        let mut keys = vec![bind(&GridKeys::MOVE), bind(&GridKeys::CHOOSE)];
        if self.pages.len() > 1 {
            keys.push(bind(&GridKeys::OTHER_PAGE));
        }
        keys
    }

    fn press(&mut self, item: &KeyItem, key: &str) -> Pressed {
        if item.is(&GridKeys::MOVE) {
            self.move_cursor(key);
            return Pressed::Moved;
        }
        if item.is(&GridKeys::OTHER_PAGE) {
            self.turn_page(item.step_of(key));
            return Pressed::Moved;
        }
        if item.is(&GridKeys::CHOOSE) {
            return Pressed::Chose(self.current);
        }
        Pressed::Passed
    }
}

/// A grid's rows made as wide as its widest, with gaps.
fn padded_grid(grid: &[Vec<GridCell>]) -> Vec<Vec<GridCell>> {
    let width = grid.iter().map(Vec::len).max().unwrap_or(1);
    grid.iter()
        .map(|cells| {
            let mut padded = cells.clone();
            padded.resize(width, GridCell::Gap);
            padded
        })
        .collect()
}

/// Where a choice is among a page's cells, as its row and column, or None.
fn find_in(cells: &[Vec<GridCell>], place: usize) -> Option<(usize, usize)> {
    cells.iter().enumerate().find_map(|(row, line)| {
        line.iter()
            .position(|cell| *cell == GridCell::Choice(place))
            .map(|column| (row, column))
    })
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
        let pages = vec![GridPage::unnamed(first), GridPage::unnamed(second)];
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

    #[test]
    fn the_arrows_move_about_the_grid_and_off_a_pages_edge_and_enter_chooses() {
        let options: Vec<String> = ["C", "D", "E"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let third = 2;
        let first_page = vec![vec![GridCell::Choice(0), GridCell::Choice(1)]];
        let second_page = vec![vec![GridCell::Choice(third)]];
        let pages = vec![
            GridPage::unnamed(first_page),
            GridPage::unnamed(second_page),
        ];
        let mut grid = GridChoices::new(options, pages, 0);
        let moving = KeyItem::of(&GridKeys::CLASS, &GridKeys::MOVE);
        let choosing = KeyItem::of(&GridKeys::CLASS, &GridKeys::CHOOSE);
        let second = 1;
        grid.press(&moving, llamatron_names::keys::RIGHT);
        assert_eq!(
            grid.press(&choosing, llamatron_names::keys::ENTER),
            Pressed::Chose(second)
        );
        grid.press(&moving, llamatron_names::keys::RIGHT);
        let second_page_place = 1;
        assert_eq!(grid.page, second_page_place);
        assert_eq!(
            grid.press(&choosing, llamatron_names::keys::ENTER),
            Pressed::Chose(third)
        );
    }
}
