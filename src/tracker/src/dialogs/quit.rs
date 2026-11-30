// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The quit dialog: quitting with unsaved changes, saved first or not.

use llamatron_strings::{labels, messages};

use super::{Answer, Then};
use crate::keybindings::{KeyClass, QuitDialog as QuitKeys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::stepping::{arrow_step, stepped_place};
use crate::ui::text::Text;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;

/// The quit dialog's answers, by their buttons' places: quit without saving, save and then quit, or cancel.
pub const QUIT_WITHOUT_SAVING: usize = 0;
pub const SAVE_THEN_QUIT: usize = 1;
const CANCEL_QUIT: usize = 2;

/// Quitting with unsaved changes: Quit without saving, Save, then Quit, and CANCEL as boxed buttons,
/// each with its key. Left and Right choose, ENTER presses, Q and S answer at once, and ESC cancels.
pub struct QuitDialog {
    choice: usize,
    then: Then,
}

impl QuitDialog {
    /// The question, its answer handed to what is given, as QUIT_WITHOUT_SAVING or SAVE_THEN_QUIT; CANCEL does nothing.
    pub fn new(then: Then) -> QuitDialog {
        QuitDialog {
            choice: QUIT_WITHOUT_SAVING,
            then,
        }
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&QuitKeys::CLASS, binding)
    }

    /// Close the dialog with an answer, which CANCEL leaves alone.
    fn answer(&mut self, app: &mut App, answer: usize) {
        app.go_back();
        if answer != CANCEL_QUIT {
            (self.then)(app, &Answer::Chosen(answer));
        }
    }
}

impl Page for QuitDialog {
    fn name(&self) -> &'static str {
        "QuitDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &QuitKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![
            Self::bind(&QuitKeys::CANCEL),
            Self::bind(&QuitKeys::SELECT).wanting_key(),
            Self::bind(&QuitKeys::PRESS),
            Self::bind(&QuitKeys::QUIT),
            Self::bind(&QuitKeys::SAVE),
        ]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&QuitKeys::CANCEL) {
            app.go_back();
        } else if item.is(&QuitKeys::SELECT) {
            let buttons = CANCEL_QUIT + 1;
            self.choice = stepped_place(self.choice, buttons, arrow_step(key));
        } else if item.is(&QuitKeys::PRESS) {
            let choice = self.choice;
            self.answer(app, choice);
        } else if item.is(&QuitKeys::QUIT) {
            self.answer(app, QUIT_WITHOUT_SAVING);
        } else if item.is(&QuitKeys::SAVE) {
            self.answer(app, SAVE_THEN_QUIT);
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys: Vec<KeyItem> = crate::ui::keys::in_order(self.class(), self.keys(app));
        let buttons: Vec<Button> = [
            QuitKeys::QUIT.name,
            QuitKeys::SAVE.name,
            QuitKeys::CANCEL.name,
        ]
        .iter()
        .zip(labels::MSG_QUIT_BUTTONS)
        .map(|(key, label)| Button::new(key, label))
        .collect();
        let lines = |inner: usize| {
            let mut lines: Vec<Text> =
                crate::ui::drawing::wrapped(messages::MSG_QUIT_UNSAVED_QUESTION, inner);
            lines.push(Text::default());
            let row = ButtonRow::new(buttons.clone(), Some(self.choice));
            lines.extend(row.boxed_lines());
            lines
        };
        Dialog::titled(
            messages::MSG_QUIT_WITHOUT_SAVING_TITLE,
            Asks::ToConfirm,
            &lines,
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
