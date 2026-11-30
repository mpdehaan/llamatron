// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The F1 dialog: the everywhere keys, then the page's own, in two columns.

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use crate::keybindings::{HelpDialog as HelpKeys, KeyClass};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;
use crate::widgets::panels::key_columns::KeyColumns;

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
        let everywhere = KeyColumns {
            keys: &self.everywhere,
            columns: HELP_COLUMNS,
        };
        let own = KeyColumns {
            keys: &self.own,
            columns: HELP_COLUMNS,
        };
        let mut lines = everywhere.lines(width);
        lines.push(Text::default());
        lines.extend(own.lines(width));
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
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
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
