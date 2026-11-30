// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The F1 dialog: the everywhere keys, then the page's own, in two columns.

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use crate::app::App;
use crate::drawing::{Style, SPACE};
use crate::keybindings::{HelpDialog as HelpKeys, KeyClass};
use crate::keys::KeyItem;
use crate::page::Page;
use crate::text::Text;
use crate::widgets::dialog::Asks;
use crate::widgets::dialog::Dialog;

/// How many columns the help's keys panel lays its keys out in.
const HELP_COLUMNS: usize = 2;

/// The F1 dialog: every key that works on a page, the everywhere keys above the page's own, laid out
/// in two columns.
pub struct HelpDialog {
    place: String,
    everywhere: Vec<KeyItem>,
    own: Vec<KeyItem>,
}

impl HelpDialog {
    /// The keys of a page: where it is, the everywhere keys and its own keys.
    pub fn new(place: &str, everywhere: Vec<KeyItem>, own: Vec<KeyItem>) -> HelpDialog {
        HelpDialog {
            place: place.to_string(),
            everywhere,
            own,
        }
    }

    /// The heading: the page whose keys these are.
    fn title(&self) -> String {
        named(
            messages::MSG_HELP_TITLE,
            &[(fill::WHERE, self.place.as_str().into())],
        )
    }

    /// The everywhere keys, a blank line and the page's own keys.
    fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = key_columns(&self.everywhere, width, HELP_COLUMNS);
        lines.push(Text::default());
        lines.extend(key_columns(&self.own, width, HELP_COLUMNS));
        lines
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&HelpKeys::CLASS, binding)
    }
}

impl Page for HelpDialog {
    fn name(&self) -> &'static str {
        "HelpDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &HelpKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![Self::bind(&HelpKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&HelpKeys::CLOSE) {
            app.go_back();
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::keys::in_order(self.class(), self.keys(app));
        let title = self.title();
        Dialog::titled(&title, Asks::ToConfirm, &|inner| self.lines(inner), &keys).drawn(width)
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }
}

/// Keys as lines of so many columns, filled down one column and then the next, each key its label reversed and what it does.
fn key_columns(items: &[KeyItem], width: usize, columns: usize) -> Vec<Text> {
    let rows = items.len().div_ceil(columns);
    let column_width = width / columns;
    (0..rows)
        .map(|row| {
            let mut line = Text::default();
            for column in 0..columns {
                if let Some(item) = items.get(row + column * rows) {
                    line.append_text(&key_cell(item, column_width));
                }
            }
            line
        })
        .collect()
}

/// One key as a cell of a width: its label in reverse video, then what it does, cut and padded to the width.
fn key_cell(item: &KeyItem, width: usize) -> Text {
    let mut cell = Text::default();
    cell.append(&format!("{SPACE}{}{SPACE}", item.label), Style::REVERSE);
    cell.append(&format!("{SPACE}{}", item.what), Style::PLAIN);
    let mut cell = cell.slice(0, width.min(cell.cell_len()));
    let room = width.saturating_sub(cell.cell_len());
    cell.append(&SPACE.repeat(room), Style::PLAIN);
    cell
}
