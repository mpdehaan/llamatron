// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The quit dialog: quitting with unsaved changes, saved first or not.

use llamatron_strings::{labels, messages};

use super::{Answer, Then};
use crate::keybindings::{KeyClass, QuitDialog as QuitKeys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::page::{Dialog, Keyed};
use crate::ui::stepping::{arrow_step, stepped_place};
use crate::ui::text::Text;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::DialogFrame;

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

    /// Close the dialog with an answer, which CANCEL leaves alone.
    fn answer(&mut self, app: &mut App, answer: usize) {
        app.go_back();
        if answer != CANCEL_QUIT {
            (self.then)(app, &Answer::Chosen(answer));
        }
    }
}

impl Keyed for QuitDialog {
    fn name(&self) -> &'static str {
        "QuitDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &QuitKeys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.act_of(item) {
            act(self, app, item, key);
        }
    }
}

/// The dialog's keys: ESC, the arrows along the buttons, ENTER on the one chosen, and a letter for each answer.
static KEYS: Offers<QuitDialog> = Offers {
    class: &QuitKeys::CLASS,
    table: &[
        Offer {
            binding: &QuitKeys::CANCEL,
            when: always,
            act: |_, app, _, _| app.go_back(),
        },
        Offer {
            binding: &QuitKeys::SELECT,
            when: always,
            act: |dialog, _, _, key| dialog.select(key),
        },
        Offer {
            binding: &QuitKeys::PRESS,
            when: always,
            act: |dialog, app, _, _| dialog.answer(app, dialog.choice),
        },
        Offer {
            binding: &QuitKeys::QUIT,
            when: always,
            act: |dialog, app, _, _| dialog.answer(app, QUIT_WITHOUT_SAVING),
        },
        Offer {
            binding: &QuitKeys::SAVE,
            when: always,
            act: |dialog, app, _, _| dialog.answer(app, SAVE_THEN_QUIT),
        },
    ],
};

impl QuitDialog {
    /// The button beside the one chosen.
    fn select(&mut self, key: &str) {
        let buttons = CANCEL_QUIT + 1;
        self.choice = stepped_place(self.choice, buttons, arrow_step(key));
    }
}

impl Dialog for QuitDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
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
        DialogFrame::titled(
            messages::MSG_QUIT_WITHOUT_SAVING_TITLE,
            Asks::ToConfirm,
            &lines,
            &keys,
        )
        .drawn(width)
    }
}
