// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The quit dialog: quitting with unsaved changes, saved first or not.

use llamatron_strings::{labels, messages};

use crate::keybindings::{KeyClass, QuitDialog as QuitKeys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::wrapped;
use crate::screen::text::Text;
use crate::widgets::controls::button::{Button, ButtonRow};
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

/// What the quit dialog answers: quit without saving, or save and then quit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitAnswer {
    WithoutSaving,
    SaveFirst,
}

/// What each of the dialog's buttons answers, in the buttons' order; CANCEL answers nothing.
const BUTTONS: [Option<QuitAnswer>; 3] = [
    Some(QuitAnswer::WithoutSaving),
    Some(QuitAnswer::SaveFirst),
    None,
];

/// What takes the quit dialog's answer.
pub(super) type ThenQuit = Box<dyn FnMut(&mut App, QuitAnswer)>;

/// Quitting with unsaved changes: Quit without saving, Save, then Quit, and CANCEL as boxed buttons,
/// each with its key. Left and Right choose, ENTER presses, Q and S answer at once, and ESC cancels.
pub struct QuitDialog {
    choice: usize,
    then: ThenQuit,
}

impl QuitDialog {
    /// The question, opening on its first button, its answer handed to what is given; CANCEL does nothing.
    pub fn new(then: ThenQuit) -> QuitDialog {
        QuitDialog { choice: 0, then }
    }

    /// Close the dialog with what a button answers, which CANCEL leaves alone.
    fn answer(&mut self, app: &mut App, answer: Option<QuitAnswer>) {
        app.go_back();
        if let Some(answer) = answer {
            (self.then)(app, answer);
        }
    }
}

impl Named for QuitDialog {
    fn name(&self) -> &'static str {
        "QuitDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &QuitKeys::CLASS
    }
}

impl Keyed for QuitDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

/// The dialog's keys: ESC, the arrows along the buttons, ENTER on the one chosen, and a letter for each answer.
static KEYS: KeyTable<QuitDialog> = KeyTable {
    class: &QuitKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &QuitKeys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &QuitKeys::SELECT,
            when: always,
            action: |dialog, _, press| dialog.select(press.key),
        },
        KeyEntry {
            binding: &QuitKeys::PRESS,
            when: always,
            action: |dialog, app, _| dialog.answer(app, BUTTONS[dialog.choice]),
        },
        KeyEntry {
            binding: &QuitKeys::QUIT,
            when: always,
            action: |dialog, app, _| dialog.answer(app, Some(QuitAnswer::WithoutSaving)),
        },
        KeyEntry {
            binding: &QuitKeys::SAVE,
            when: always,
            action: |dialog, app, _| dialog.answer(app, Some(QuitAnswer::SaveFirst)),
        },
    ],
};

impl QuitDialog {
    /// The button beside the one chosen.
    fn select(&mut self, key: &str) {
        self.choice = stepped_place(self.choice, BUTTONS.len(), arrow_step(key));
    }
}

impl Dialog for QuitDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys: Vec<KeyItem> = in_order(self.class(), self.keys(app));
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
            let mut lines: Vec<Text> = wrapped(messages::MSG_QUIT_UNSAVED_QUESTION, inner);
            lines.push(Text::default());
            let row = ButtonRow::new(buttons.clone(), Some(self.choice));
            lines.extend(row.boxed_lines());
            lines
        };
        DialogFrame::titled(
            messages::MSG_QUIT_WITHOUT_SAVING_TITLE,
            TitleKind::Confirm,
            &lines,
            &keys,
        )
        .drawn(width)
    }
}
