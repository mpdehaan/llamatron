// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks whether to save before quitting.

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitAnswer {
    WithoutSaving,
    SaveFirst,
}

const BUTTONS: [Option<QuitAnswer>; 3] = [
    Some(QuitAnswer::WithoutSaving),
    Some(QuitAnswer::SaveFirst),
    None,
];

pub(super) type ThenQuit = Box<dyn FnMut(&mut App, QuitAnswer)>;

pub struct QuitDialog {
    choice: usize,
    then: ThenQuit,
}

impl QuitDialog {
    pub fn new(then: ThenQuit) -> QuitDialog {
        QuitDialog { choice: 0, then }
    }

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
