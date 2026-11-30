// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The grid picker: choices in columns, over pages turned with Tab.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use super::{Answer, Then, TITLE_GAP};
use crate::forms::nodes::GridCell;
use crate::keybindings::{GridChoiceDialog as GridKeys, KeyClass};
use crate::ui::app::App;
use crate::ui::drawing::{fit, Style, SPACE};
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Dialog;
use crate::widgets::panels::dialog::Heading;
use crate::widgets::panels::dialog::DIALOG_WIDTH;
use crate::widgets::panels::grid_picker::GridChoices;
use crate::widgets::{Pressed, Widget};

/// Choices laid out in a grid, with a line under it saying what the chosen one is. Up and Down
/// keep to a column; Left and Right go to the next column across, landing on the choice nearest the row the cursor was on.
/// A grid may have pages, named on the top line, which Tab and Shift+Tab turn, and Left and Right off a page's edge; every
/// page is drawn as wide and as tall as the largest, so the box keeps its size.
pub struct GridChoiceDialog {
    title: String,
    /// The grid, the widget that answers the grid's keys.
    grid: GridChoices,
    /// What each choice is, said under the grid, where the picker says so.
    details: Option<Vec<String>>,
    /// What takes the answer in place of the page that opened the picker, where something does.
    pub then: Option<Then>,
}

impl GridChoiceDialog {
    /// A grid picker under a title, with what each choice is said under it where details are given.
    pub fn new(title: &str, grid: GridChoices, details: Option<Vec<String>>) -> GridChoiceDialog {
        GridChoiceDialog {
            title: title.to_string(),
            grid,
            details,
            then: None,
        }
    }

    /// Choose the cell under the cursor: the picker closes and answers with it.
    fn choose(&mut self, app: &mut App, chosen: usize) {
        app.go_back();
        let answer = Answer::Chosen(chosen);
        match self.then.as_mut() {
            Some(then) => then(app, &answer),
            None => app.answer(answer),
        }
    }

    /// The top line: the title, and where there are pages, each page's name, the current one reversed, with the keys that
    /// reach the others.
    fn heading(&self, width: usize) -> Vec<Text> {
        let pages = &self.grid.pages;
        let page = self.grid.page;
        if pages.len() == 1 {
            return vec![Text::styled(&self.title, Style::BOLD)];
        }
        let mut tabs = Text::default();
        if page > 0 {
            tabs.append(marks::MSG_PREVIOUS_PAGE_MARK, Style::BOLD);
        }
        for (number, (name, _)) in pages.iter().enumerate() {
            let tab = named(
                marks::MSG_PAGE_TAB,
                &[(fill::NAME, name.as_deref().unwrap_or_default().into())],
            );
            tabs.append(
                &tab,
                if number == page {
                    Style::REVERSE
                } else {
                    Style::DIM
                },
            );
            if number < pages.len() - 1 || page < pages.len() - 1 {
                tabs.append(SPACE, Style::PLAIN);
            }
        }
        if page < pages.len() - 1 {
            tabs.append(marks::MSG_NEXT_PAGE_MARK, Style::BOLD);
        }
        // The page names always fit, so the title is cut short rather than widening the dialog.
        let mut line = Text::styled(
            &fit(
                &self.title,
                width.saturating_sub(tabs.cell_len() + TITLE_GAP),
            ),
            Style::BOLD,
        );
        let room = width.saturating_sub(line.cell_len() + tabs.cell_len());
        line.append(&SPACE.repeat(room), Style::PLAIN);
        line.append_text(&tabs);
        vec![line]
    }

    /// The grid's lines for the current page, made up to the tallest page's height, then what the chosen one is.
    fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = self.grid.lines();
        if let Some(details) = &self.details {
            lines.push(Text::default());
            lines.push(Text::plain(&fit(
                details.get(self.grid.current).map_or("", String::as_str),
                width,
            )));
        }
        lines
    }
}

impl Page for GridChoiceDialog {
    fn name(&self) -> &'static str {
        "GridChoiceDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &GridKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = vec![KeyItem::of(&GridKeys::CLASS, &GridKeys::CANCEL)];
        keys.extend(self.grid.keys());
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&GridKeys::CANCEL) {
            app.go_back();
            return;
        }
        if let Pressed::Chose(chosen) = self.grid.press(item, key) {
            self.choose(app, chosen);
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        let dialog = Dialog {
            heading: Heading::Made(&|inner| self.heading(inner)),
            lines: &|inner| self.lines(inner),
            keys: &keys,
            wanted_width: DIALOG_WIDTH,
        };
        dialog.drawn(width)
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }
}

/// A grid's rows from columns of groups, each a heading and its choices' places, with a gap between the groups of a
/// column; a shorter column is blank below its end.
pub fn grouped_grid(columns: &[Vec<(String, Vec<usize>)>]) -> Vec<Vec<GridCell>> {
    let built: Vec<Vec<GridCell>> = columns
        .iter()
        .map(|groups| {
            let mut cells = Vec::new();
            for (heading, items) in groups {
                if !cells.is_empty() {
                    cells.push(GridCell::Gap);
                }
                cells.push(GridCell::Heading(heading.clone()));
                cells.extend(items.iter().map(|place| GridCell::Choice(*place)));
            }
            cells
        })
        .collect();
    let height = built.iter().map(Vec::len).max().unwrap_or(0);
    (0..height)
        .map(|row| {
            built
                .iter()
                .map(|cells| cells.get(row).cloned().unwrap_or(GridCell::Gap))
                .collect()
        })
        .collect()
}
