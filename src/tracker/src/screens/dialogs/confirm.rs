// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The confirm dialog: a question answered YES or NO.

use llamatron_strings::labels;

use super::{dialog_box, message_lines, Answer, Then};
use crate::app::App;
use crate::keybindings::{ConfirmDialog as ConfirmKeys, KeyClass};
use crate::keys::KeyItem;
use crate::page::Page;
use crate::stepping::{arrow_step, stepped_place};
use crate::text::Text;

/// The YES button's place among a question's buttons, and NO's.
const YES: usize = 0;
const NO: usize = 1;

/// A YES or NO question: Left and Right move between the buttons, ENTER presses the selected one,
/// and ESC answers NO. YES runs what the dialog was given, or hands YES back to the page that opened it; NO does nothing.
pub struct ConfirmDialog {
    title: String,
    messages: Vec<String>,
    /// A question whose YES gives something up, its title red so that it isn't answered by habit.
    deletes: bool,
    choice: usize,
    then: Option<Then>,
}

/// The button a question opens on: YES, or NO where YES is easy to give by accident.
#[derive(Clone, Copy, PartialEq)]
pub enum OpensOn {
    Yes,
    No,
}

/// What a question asks: to confirm, or to delete, which it says as a deletion's question does.
#[derive(Clone, Copy, PartialEq)]
pub enum Asks {
    ToConfirm,
    ToDelete,
}

impl ConfirmDialog {
    /// A question, opening on the button asked for.
    pub fn new(title: &str, messages: Vec<String>, opens_on: OpensOn, asks: Asks) -> ConfirmDialog {
        let choice = match opens_on {
            OpensOn::Yes => YES,
            OpensOn::No => NO,
        };
        ConfirmDialog {
            title: title.to_string(),
            messages,
            deletes: asks == Asks::ToDelete,
            choice,
            then: None,
        }
    }

    /// The question running something on YES.
    pub fn then(mut self, then: Then) -> ConfirmDialog {
        self.then = Some(then);
        self
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&ConfirmKeys::CLASS, binding)
    }
}

impl Page for ConfirmDialog {
    fn name(&self) -> &'static str {
        "ConfirmDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &ConfirmKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![
            Self::bind(&ConfirmKeys::NO),
            Self::bind(&ConfirmKeys::SELECT).wanting_key(),
            Self::bind(&ConfirmKeys::ANSWER),
        ]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ConfirmKeys::NO) {
            app.go_back();
        } else if item.is(&ConfirmKeys::SELECT) {
            let buttons = NO + 1;
            self.choice = stepped_place(self.choice, buttons, arrow_step(key));
        } else if item.is(&ConfirmKeys::ANSWER) {
            app.go_back();
            if self.choice != YES {
                return;
            }
            let answer = Answer::Chosen(YES);
            match self.then.as_mut() {
                Some(then) => then(app, &answer),
                None => app.answer(answer),
            }
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::keys::in_order(self.class(), self.keys(app));
        let lines = |inner: usize| {
            message_lines(
                &self.messages,
                labels::MSG_CONFIRM_BUTTONS,
                self.choice,
                inner,
            )
        };
        dialog_box(&self.title, self.deletes, &lines, &keys, width)
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }
}
