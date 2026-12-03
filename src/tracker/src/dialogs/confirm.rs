// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The confirm dialog: a question answered YES or NO.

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

/// The YES button's place among a question's buttons, and NO's.
const YES: usize = 0;
const NO: usize = 1;

/// A YES or NO question: Left and Right move between the buttons, ENTER presses the selected one,
/// and ESC answers NO. YES runs what the dialog was given, or hands YES back to the page that opened it; NO does nothing.
pub struct ConfirmDialog {
    title: String,
    messages: Vec<String>,
    /// A question whose YES gives something up, its title red so that it isn't answered by habit.
    asks: TitleKind,
    /// YES and NO, the widget that moves between them and presses the selected one.
    buttons: ButtonRow,
    then: Option<Then>,
}

/// The button a question opens on: YES, or NO where YES is easy to give by accident.
#[derive(Clone, Copy, PartialEq)]
pub enum OpensOn {
    Yes,
    No,
}

impl ConfirmDialog {
    /// A question, opening on the button asked for.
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

    /// The question running something on YES.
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
