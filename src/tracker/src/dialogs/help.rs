// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The F1 dialog, which lists the keys that work everywhere and then the page's own.

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use crate::keybindings::{Binding, HelpDialog as HelpKeys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::key_columns::KeyColumns;

const HELP_COLUMNS: usize = 2;

pub struct HelpDialog {
    place: String,
    everywhere: Vec<KeyItem>,
    own: Vec<KeyItem>,
}

impl HelpDialog {
    pub fn new(place: &str, everywhere: Vec<KeyItem>, own: Vec<KeyItem>) -> HelpDialog {
        HelpDialog {
            place: place.to_string(),
            everywhere,
            own,
        }
    }

    fn title(&self) -> String {
        named(
            messages::MSG_HELP_TITLE,
            &[(fill::WHERE, self.place.as_str().into())],
        )
    }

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

    fn bind(binding: &'static Binding) -> KeyItem {
        KeyItem::of(&HelpKeys::CLASS, binding)
    }
}

impl Named for HelpDialog {
    fn name(&self) -> &'static str {
        "HelpDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &HelpKeys::CLASS
    }
}

impl Keyed for HelpDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![Self::bind(&HelpKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&HelpKeys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for HelpDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let title = self.title();
        DialogFrame::titled(
            &title,
            TitleKind::Confirm,
            &|inner| self.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}
