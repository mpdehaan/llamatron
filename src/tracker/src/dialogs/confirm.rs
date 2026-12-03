// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks a question that is answered with YES or NO.

use llamatron_strings::labels;

use super::{message_lines, Answer, Then};
use crate::keybindings::{Binding, ConfirmDialog as ConfirmKeys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::{PressOutcome, Widget};

const YES: usize = 0;
const NO: usize = 1;

pub struct ConfirmDialog {
    title: String,
    messages: Vec<String>,
    asks: TitleKind,
    buttons: ButtonRow,
    then: Option<Then>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum OpensOn {
    Yes,
    No,
}

impl ConfirmDialog {
    pub fn new(
        title: &str,
        messages: Vec<String>,
        opens_on: OpensOn,
        asks: TitleKind,
    ) -> ConfirmDialog {
        let choice = match opens_on {
            OpensOn::Yes => YES,
            OpensOn::No => NO,
        };
        ConfirmDialog {
            title: title.to_string(),
            messages,
            asks,
            buttons: ButtonRow::named(labels::MSG_CONFIRM_BUTTONS, Some(choice)),
            then: None,
        }
    }

    pub fn then(mut self, then: Then) -> ConfirmDialog {
        self.then = Some(then);
        self
    }

    fn bind(binding: &'static Binding) -> KeyItem {
        KeyItem::of(&ConfirmKeys::CLASS, binding)
    }
}

impl Named for ConfirmDialog {
    fn name(&self) -> &'static str {
        "ConfirmDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &ConfirmKeys::CLASS
    }
}

impl Keyed for ConfirmDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = vec![Self::bind(&ConfirmKeys::NO)];
        keys.extend(self.buttons.keys());
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ConfirmKeys::NO) {
            app.go_back();
            return;
        }
        let PressOutcome::Chosen(chosen) = self.buttons.press(item, key) else {
            return;
        };
        app.go_back();
        if chosen != YES {
            return;
        }
        let answer = Answer::Yes;
        match self.then.as_mut() {
            Some(then) => then(app, &answer),
            None => app.answer(answer),
        }
    }
}

impl Dialog for ConfirmDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let lines = |inner: usize| message_lines(&self.messages, &self.buttons, inner);
        DialogFrame::titled(&self.title, self.asks, &lines, &keys).drawn(width)
    }
}
