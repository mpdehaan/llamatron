// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The message dialog: one thing said, waiting for OK.

use llamatron_strings::labels;

use super::message_lines;
use crate::keybindings::{KeyClass, MessageDialog as MessageKeys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;

/// A dialog that says one thing and waits for OK.
pub struct MessageDialog {
    title: String,
    messages: Vec<String>,
}

impl MessageDialog {
    /// A message under a title.
    pub fn new(title: &str, messages: Vec<String>) -> MessageDialog {
        MessageDialog {
            title: title.to_string(),
            messages,
        }
    }
}

impl Page for MessageDialog {
    fn name(&self) -> &'static str {
        "MessageDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &MessageKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&MessageKeys::CLASS, &MessageKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&MessageKeys::CLOSE) {
            app.go_back();
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        let only = 0;
        let ok_button = ButtonRow::named(&[labels::MSG_OK_BUTTON], Some(only));
        Dialog::titled(
            &self.title,
            Asks::ToConfirm,
            &|inner| message_lines(&self.messages, &ok_button, inner),
            &keys,
        )
        .drawn(width)
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }
}
