// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker that shows its choices in a grid, on one or more pages.

use crate::keybindings::GridPicker as GridKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, StepWay};
use crate::prelude::*;
use crate::screen::drawing::{fit, Styles, SPACE};
use crate::screen::text::cell_width;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::{PressOutcome, Widget};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GridPickerCell {
    Choice(usize),
    Heading(String),
    Gap,
}

const CHOICE_PADDING: usize = 2;
const COLUMN_PADDING: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GridPickerPage {
    pub(crate) name: Option<String>,
    pub(crate) rows: Vec<Vec<GridPickerCell>>,
}

impl GridPickerPage {
    pub(crate) fn unnamed(rows: Vec<Vec<GridPickerCell>>) -> GridPickerPage {
        GridPickerPage { name: None, rows }
    }

    pub(crate) fn named(name: &str, rows: Vec<Vec<GridPickerCell>>) -> GridPickerPage {
        GridPickerPage { name: Some(name.to_string()), rows }
    }
}

pub(crate) struct GridPicker<'a> {
    pub(crate) options: &'a [String],
    pub(crate) pages: &'a [GridPickerPage],
    pub(crate) page: usize,
    pub(crate) current: usize,
}

impl GridPicker<'_> {
    pub(crate) fn lines(&self) -> Vec<Text> {
        let widths = self.column_widths();
        let grid = &self.pages[self.page].rows;
        let mut lines: Vec<Text> =
            grid.iter().map(|cells| self.grid_line(cells, &widths)).collect();
        let tallest = self.pages.iter().map(|page| page.rows.len()).max().unwrap_or(0);
        lines.resize(tallest.max(lines.len()), Text::default());
        lines
    }

    fn text_width(&self, cell: &GridPickerCell) -> usize {
        match cell {
            GridPickerCell::Choice(option) => cell_width(&self.options[*option]),
            GridPickerCell::Heading(text) => cell_width(text),
            GridPickerCell::Gap => 0,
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
        widths.into_iter().map(|width| width + COLUMN_PADDING).collect()
    }

    fn grid_line(&self, cells: &[GridPickerCell], widths: &[usize]) -> Text {
        let mut line = Text::default();
        for (cell, width) in cells.iter().zip(widths) {
            line.append_text(&self.cell_text(cell, *width));
        }
        line
    }

    fn cell_text(&self, cell: &GridPickerCell, width: usize) -> Text {
        match cell {
            GridPickerCell::Gap => Text::styled(&SPACE.repeat(width), Styles::PLAIN),
            GridPickerCell::Heading(text) => {
                Text::styled(&fit(&format!("{SPACE}{text}"), width), Styles::BOLD)
            }
            GridPickerCell::Choice(option) => {
                let text = &self.options[*option];
                let style = if *option == self.current { Styles::REVERSE } else { Styles::PLAIN };
                // Starts with empty text so that the padding does not take the choice's style.
                let mut shown = Text::default();
                shown.append(&format!("{SPACE}{text}{SPACE}"), style);
                let padding = width.saturating_sub(cell_width(text) + CHOICE_PADDING);
                shown.append(&SPACE.repeat(padding), Styles::PLAIN);
                shown
            }
        }
    }
}

pub(crate) struct GridPickerChoices {
    pub(crate) options: Vec<String>,
    pub(crate) pages: Vec<GridPickerPage>,
    page_cells: Vec<Vec<Vec<GridPickerCell>>>,
    pub(crate) page: usize,
    pub(crate) current: usize,
}

impl GridPickerChoices {
    pub(crate) fn new(
        options: Vec<String>,
        pages: Vec<GridPickerPage>,
        current: usize,
    ) -> GridPickerChoices {
        let page_cells: Vec<Vec<Vec<GridPickerCell>>> =
            pages.iter().map(|page| padded_grid(&page.rows)).collect();
        let page =
            page_cells.iter().position(|cells| find_choice(cells, current).is_some()).unwrap_or(0);
        GridPickerChoices { options, pages, page_cells, page, current }
    }

    pub(crate) fn lines(&self) -> Vec<Text> {
        let grid = GridPicker {
            options: &self.options,
            pages: &self.pages,
            page: self.page,
            current: self.current,
        };
        grid.lines()
    }

    fn cells(&self) -> &Vec<Vec<GridPickerCell>> {
        &self.page_cells[self.page]
    }

    fn width(&self) -> usize {
        self.cells().first().map_or(0, Vec::len)
    }

    fn option_at(&self, row: usize, column: usize) -> Option<usize> {
        match self.cells().get(row).and_then(|cells| cells.get(column)) {
            Some(GridPickerCell::Choice(option)) => Some(*option),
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

    fn go_to_page(&mut self, step: StepWay, row: usize, column: usize) {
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
        if let Some(found) = columns.into_iter().find_map(|column| self.nearest(row, column)) {
            self.current = found;
        }
    }

    fn turn_page(&mut self, step: StepWay) {
        if self.has_page(step) {
            let (row, column) = self.cursor_cell();
            self.go_to_page(step, row, column);
        }
    }

    fn has_page(&self, step: StepWay) -> bool {
        let turned = self.page as i64 + step.offset();
        turned >= 0 && turned < self.pages.len() as i64
    }

    fn leave_page_edge(&mut self, step: StepWay, row: usize, width: usize) {
        if self.has_page(step) {
            let column = match step {
                StepWay::Forward => 0,
                StepWay::Back => width,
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

    fn move_vertically(&mut self, step: StepWay) {
        let (row, column) = self.cursor_cell();
        let width = self.width();
        let rows: Vec<usize> = match step {
            StepWay::Back => (0..row).rev().collect(),
            StepWay::Forward => (row + 1..self.cells().len()).collect(),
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

    fn move_horizontally(&mut self, step: StepWay) {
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

impl Widget for GridPickerChoices {
    fn measure(&self, _width: usize) -> Size {
        let lines = self.lines();
        Size { width: lines.iter().map(Text::cell_len).max().unwrap_or(0), height: lines.len() }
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

fn padded_grid(grid: &[Vec<GridPickerCell>]) -> Vec<Vec<GridPickerCell>> {
    let width = grid.iter().map(Vec::len).max().unwrap_or(1);
    grid.iter()
        .map(|cells| {
            let mut padded = cells.clone();
            padded.resize(width, GridPickerCell::Gap);
            padded
        })
        .collect()
}

fn find_choice(cells: &[Vec<GridPickerCell>], option: usize) -> Option<(usize, usize)> {
    cells.iter().enumerate().find_map(|(row, line)| {
        line.iter()
            .position(|cell| *cell == GridPickerCell::Choice(option))
            .map(|column| (row, column))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_is_as_tall_as_the_tallest_and_its_columns_line_up() {
        let options: Vec<String> =
            ["C", "D", "E", "F#"].iter().map(|name| name.to_string()).collect();
        let third_choice = 2;
        let fourth_choice = 3;
        let heading = "sharp";
        let first = vec![vec![GridPickerCell::Choice(0), GridPickerCell::Choice(1)]];
        let second = vec![
            vec![GridPickerCell::Choice(third_choice), GridPickerCell::Gap],
            vec![
                GridPickerCell::Choice(fourth_choice),
                GridPickerCell::Heading(heading.to_string()),
            ],
        ];
        let pages = vec![GridPickerPage::unnamed(first), GridPickerPage::unnamed(second)];
        let picker = GridPicker { options: &options, pages: &pages, page: 0, current: 1 };
        let lines = picker.lines();
        let tallest = 2;
        assert_eq!(lines.len(), tallest);
        let other = GridPicker { page: 1, ..picker };
        let widths: Vec<usize> = other.lines().iter().map(Text::cell_len).collect();
        assert_eq!(widths[0], widths[1]);
    }

    #[test]
    fn the_arrows_move_about_the_grid_and_off_a_pages_edge_and_enter_chooses() {
        let options: Vec<String> = ["C", "D", "E"].iter().map(|name| name.to_string()).collect();
        let third = 2;
        let first_page = vec![vec![GridPickerCell::Choice(0), GridPickerCell::Choice(1)]];
        let second_page = vec![vec![GridPickerCell::Choice(third)]];
        let pages = vec![GridPickerPage::unnamed(first_page), GridPickerPage::unnamed(second_page)];
        let mut grid = GridPickerChoices::new(options, pages, 0);
        let moving = KeyItem::of(&GridKeys::CLASS, &GridKeys::MOVE);
        let choosing = KeyItem::of(&GridKeys::CLASS, &GridKeys::CHOOSE);
        let second = 1;
        grid.press(&moving, crate::keys::constants::keys::RIGHT);
        assert_eq!(
            grid.press(&choosing, crate::keys::constants::keys::ENTER),
            PressOutcome::Chosen(second)
        );
        grid.press(&moving, crate::keys::constants::keys::RIGHT);
        let second_page_place = 1;
        assert_eq!(grid.page, second_page_place);
        assert_eq!(
            grid.press(&choosing, crate::keys::constants::keys::ENTER),
            PressOutcome::Chosen(third)
        );
    }
}
