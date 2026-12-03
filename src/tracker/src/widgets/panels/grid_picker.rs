// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker that shows its choices in a grid, on one or more pages.

use crate::keybindings::GridPicker as GridKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, Step};
use crate::screen::drawing::{fit, Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::{PressOutcome, Widget};

#[derive(Clone, Debug, PartialEq)]
pub enum GridCell {
    Choice(usize),
    Heading(String),
    Gap,
}

const CHOICE_PADDING: usize = 2;
const COLUMN_PADDING: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct GridPage {
    pub name: Option<String>,
    pub rows: Vec<Vec<GridCell>>,
}

impl GridPage {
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

pub struct GridPicker<'a> {
    pub options: &'a [String],
    pub pages: &'a [GridPage],
    pub page: usize,
    pub current: usize,
}

impl GridPicker<'_> {
    pub fn lines(&self) -> Vec<Text> {
        let widths = self.column_widths();
        let grid = &self.pages[self.page].rows;
        let mut lines: Vec<Text> = grid
            .iter()
            .map(|cells| self.grid_line(cells, &widths))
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

    fn text_width(&self, cell: &GridCell) -> usize {
        match cell {
            GridCell::Choice(option) => cell_width(&self.options[*option]),
            GridCell::Heading(text) => cell_width(text),
            GridCell::Gap => 0,
        }
    }

    /// Widths come from every page, so that the columns do not move when the page changes.
    fn column_widths(&self) -> Vec<usize> {
        let mut widths: Vec<usize> = Vec::new();
        for cells in self.pages.iter().flat_map(|page| &page.rows) {
            if widths.len() < cells.len() {
                widths.resize(cells.len(), 0);
            }
            for (column, cell) in cells.iter().enumerate() {
                widths[column] = widths[column].max(self.text_width(cell));
            }
        }
        widths
            .into_iter()
            .map(|width| width + COLUMN_PADDING)
            .collect()
    }

    fn grid_line(&self, cells: &[GridCell], widths: &[usize]) -> Text {
        let mut line = Text::default();
        for (cell, width) in cells.iter().zip(widths) {
            line.append_text(&self.cell_text(cell, *width));
        }
        line
    }

    fn cell_text(&self, cell: &GridCell, width: usize) -> Text {
        match cell {
            GridCell::Gap => Text::styled(&SPACE.repeat(width), Style::PLAIN),
            GridCell::Heading(text) => {
                Text::styled(&fit(&format!("{SPACE}{text}"), width), Style::BOLD)
            }
            GridCell::Choice(option) => {
                let text = &self.options[*option];
                let style = if *option == self.current {
                    Style::REVERSE
                } else {
                    Style::PLAIN
                };
                // Starts with empty text so that the padding does not take the choice's style.
                let mut shown = Text::default();
                shown.append(&format!("{SPACE}{text}{SPACE}"), style);
                let padding = width.saturating_sub(cell_width(text) + CHOICE_PADDING);
                shown.append(&SPACE.repeat(padding), Style::PLAIN);
                shown
            }
        }
    }
}

pub struct GridChoices {
    pub options: Vec<String>,
    pub pages: Vec<GridPage>,
    page_cells: Vec<Vec<Vec<GridCell>>>,
    pub page: usize,
    pub current: usize,
}

impl GridChoices {
    pub fn new(options: Vec<String>, pages: Vec<GridPage>, current: usize) -> GridChoices {
        let page_cells: Vec<Vec<Vec<GridCell>>> =
            pages.iter().map(|page| padded_grid(&page.rows)).collect();
        let page = page_cells
            .iter()
            .position(|cells| find_choice(cells, current).is_some())
            .unwrap_or(0);
        GridChoices {
            options,
            pages,
            page_cells,
            page,
            current,
        }
    }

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

    fn width(&self) -> usize {
        self.cells().first().map_or(0, Vec::len)
    }

    fn option_at(&self, row: usize, column: usize) -> Option<usize> {
        match self.cells().get(row).and_then(|cells| cells.get(column)) {
            Some(GridCell::Choice(option)) => Some(*option),
            _ => None,
        }
    }

    fn cursor_cell(&self) -> (usize, usize) {
        find_choice(self.cells(), self.current).unwrap_or((0, 0))
    }

    fn nearest(&self, row: usize, column: usize) -> Option<usize> {
        (0..self.cells().len())
            .filter(|other| self.option_at(*other, column).is_some())
            .min_by_key(|other| (other.abs_diff(row), *other))
            .and_then(|other| self.option_at(other, column))
    }

    fn go_to_page(&mut self, step: Step, row: usize, column: usize) {
        let count = self.pages.len() as i64;
        self.page = (self.page as i64 + step.offset()).rem_euclid(count) as usize;
        let width = self.width();
        if width == 0 {
            return;
        }
        let column = column.min(width - 1);
        let mut columns = vec![column];
        if column == 0 {
            columns.extend(1..width);
        } else {
            columns.extend((0..column).rev());
        }
        columns.extend(0..width);
        if let Some(found) = columns
            .into_iter()
            .find_map(|column| self.nearest(row, column))
        {
            self.current = found;
        }
    }

    fn turn_page(&mut self, step: Step) {
        if self.has_page(step) {
            let (row, column) = self.cursor_cell();
            self.go_to_page(step, row, column);
        }
    }

    fn has_page(&self, step: Step) -> bool {
        let turned = self.page as i64 + step.offset();
        turned >= 0 && turned < self.pages.len() as i64
    }

    fn leave_page_edge(&mut self, step: Step, row: usize, width: usize) {
        if self.has_page(step) {
            let column = match step {
                Step::Forward => 0,
                Step::Back => width,
            };
            self.go_to_page(step, row, column);
        }
    }

    fn move_cursor(&mut self, key: &str) {
        let direction = arrow_direction(key);
        if direction.is_vertical() {
            self.move_vertically(direction.step());
        } else {
            self.move_horizontally(direction.step());
        }
    }

    fn move_vertically(&mut self, step: Step) {
        let (row, column) = self.cursor_cell();
        let width = self.width();
        let rows: Vec<usize> = match step {
            Step::Back => (0..row).rev().collect(),
            Step::Forward => (row + 1..self.cells().len()).collect(),
        };
        let mut columns = vec![column];
        columns.extend(0..width);
        for column in columns {
            if let Some(found) = rows.iter().find_map(|other| self.option_at(*other, column)) {
                self.current = found;
                return;
            }
        }
    }

    fn move_horizontally(&mut self, step: Step) {
        let (row, column) = self.cursor_cell();
        let width = self.width();
        for offset in 1..=width as i64 {
            let mut target = column as i64 + step.offset() * offset;
            if target < 0 || target >= width as i64 {
                if self.pages.len() > 1 {
                    self.leave_page_edge(step, row, width);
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

    fn keys(&self) -> Vec<KeyItem> {
        let bind = |binding| KeyItem::of(&GridKeys::CLASS, binding);
        let mut keys = vec![bind(&GridKeys::MOVE), bind(&GridKeys::CHOOSE)];
        if self.pages.len() > 1 {
            keys.push(bind(&GridKeys::OTHER_PAGE));
        }
        keys
    }

    fn press(&mut self, item: &KeyItem, key: &str) -> PressOutcome {
        if item.is(&GridKeys::MOVE) {
            self.move_cursor(key);
            return PressOutcome::Changed;
        }
        if item.is(&GridKeys::OTHER_PAGE) {
            self.turn_page(item.step_of(key));
            return PressOutcome::Changed;
        }
        if item.is(&GridKeys::CHOOSE) {
            return PressOutcome::Chosen(self.current);
        }
        PressOutcome::NotHandled
    }
}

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

fn find_choice(cells: &[Vec<GridCell>], option: usize) -> Option<(usize, usize)> {
    cells.iter().enumerate().find_map(|(row, line)| {
        line.iter()
            .position(|cell| *cell == GridCell::Choice(option))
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
            PressOutcome::Chosen(second)
        );
        grid.press(&moving, llamatron_names::keys::RIGHT);
        let second_page_place = 1;
        assert_eq!(grid.page, second_page_place);
        assert_eq!(
            grid.press(&choosing, llamatron_names::keys::ENTER),
            PressOutcome::Chosen(third)
        );
    }
}
