// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The message dialog: one thing said, waiting for OK.

use llamatron_strings::labels;

use super::message_lines;
use crate::keybindings::{KeyClass, MessageDialog as MessageKeys};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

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

impl Named for MessageDialog {
    fn name(&self) -> &'static str {
        "MessageDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &MessageKeys::CLASS
    }
}

impl Keyed for MessageDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&MessageKeys::CLASS, &MessageKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&MessageKeys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for MessageDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let only = 0;
        let ok_button = ButtonRow::named(&[labels::MSG_OK_BUTTON], Some(only));
        DialogFrame::titled(
            &self.title,
            TitleKind::Confirm,
            &|inner| message_lines(&self.messages, &ok_button, inner),
            &keys,
        )
        .drawn(width)
    }
}
