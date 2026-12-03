// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt: a line to type a name or a number on, and the reading of a typed integer or length that every prompt
//! asking for one shares.

use llamatron_math::Rational;
use llamatron_names::fill;
use llamatron_strings::{errors, marks, named};

use super::{Answer, Then};
use crate::keybindings::{KeyClass, PromptDialog as PromptKeys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

/// A line to type a name or a number on, the cursor moved by Left and Right.
pub struct PromptDialog {
    pub title: String,
    pub label: String,
    pub value: String,
    pub cursor: usize,
    pub max_length: Option<usize>,
    pub then: Option<Then>,
}

impl PromptDialog {
    /// The prompt running something with what was typed, in place of handing it back to the page that opened it.
    pub fn then(mut self, then: Then) -> PromptDialog {
        self.then = Some(then);
        self
    }

    /// A prompt holding a value to change, the cursor after it.
    pub fn new(title: &str, value: &str) -> PromptDialog {
        PromptDialog {
            title: title.to_string(),
            label: String::new(),
            value: value.to_string(),
            cursor: cell_width(value),
            max_length: None,
            then: None,
        }
    }

    /// The typed line: the mark, the label and the text around the cursor, the cursor's character reversed.
    fn typed_line(&self, width: usize) -> Text {
        let characters: Vec<char> = self.value.chars().collect();
        let shown =
            width.saturating_sub(cell_width(marks::MSG_PROMPT_MARK) + cell_width(&self.label) + 1);
        let start = (self.cursor + 1).saturating_sub(shown);
        let text: Vec<char> = characters.iter().skip(start).take(shown).copied().collect();
        let at = self.cursor - start;
        let before: String = text[..at.min(text.len())].iter().collect();
        let mut line = Text::plain(&format!("{}{}{before}", marks::MSG_PROMPT_MARK, self.label));
        let under: String = text
            .get(at)
            .map_or(SPACE.to_string(), |character| character.to_string());
        line.append(&under, Style::REVERSE);
        let after: String = text.iter().skip(at + 1).collect();
        line.append(&after, Style::PLAIN);
        line
    }
}

impl Named for PromptDialog {
    fn name(&self) -> &'static str {
        "PromptDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &PromptKeys::CLASS
    }
}

impl Keyed for PromptDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }

    fn type_text(&mut self, _app: &mut App, character: char) {
        if self
            .max_length
            .is_some_and(|most| cell_width(&self.value) >= most)
        {
            return;
        }
        let mut characters: Vec<char> = self.value.chars().collect();
        characters.insert(self.cursor, character);
        self.value = characters.into_iter().collect();
        self.cursor += 1;
    }

    fn takes_text(&self) -> bool {
        true
    }
}

impl Dialog for PromptDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(
            &self.title,
            TitleKind::Confirm,
            &|inner| vec![self.typed_line(inner)],
            &keys,
        )
        .drawn(width)
    }
}

/// A typed integer, or None with the status line saying why the text is not one.
pub(crate) fn typed_integer(app: &mut App, text: &str) -> Option<i64> {
    let Ok(number) = text.trim().parse::<i64>() else {
        app.refuse(&named(
            errors::ERR_TYPED_NOT_AN_INTEGER,
            &[(fill::TEXT, text.into())],
        ));
        return None;
    };
    Some(number)
}

/// A typed length of more than nothing and at most the longest, or None with the status line saying why not.
pub(crate) fn typed_length(app: &mut App, text: &str, longest: Rational) -> Option<Rational> {
    let text = text.trim();
    let Ok(length) = Rational::parse(text) else {
        app.refuse(&named(
            errors::ERR_NOT_A_LENGTH,
            &[(fill::TEXT, text.into())],
        ));
        return None;
    };
    if length <= Rational::ZERO || length > longest {
        app.refuse(&named(
            errors::ERR_LENGTH_OUT_OF_RANGE,
            &[(fill::MOST, longest.to_string().as_str().into())],
        ));
        return None;
    }
    Some(length)
}

/// The prompt's keys: ESC, the arrows along the text, ENTER to answer and Bksp to erase.
static KEYS: KeyTable<PromptDialog> = KeyTable {
    class: &PromptKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &PromptKeys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &PromptKeys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &PromptKeys::DONE,
            when: always,
            action: |dialog, app, _| dialog.done(app),
        },
        KeyEntry {
            binding: &PromptKeys::ERASE,
            when: always,
            action: |dialog, _, _| dialog.erase(),
        },
    ],
};

impl PromptDialog {
    /// The cursor a character left or right, standing before any character or after the last.
    fn move_cursor(&mut self, key: &str) {
        let places = cell_width(&self.value) + 1;
        self.cursor = stepped_place(self.cursor, places, arrow_step(key));
    }

    /// ENTER: the dialog closed with the text typed as its answer.
    fn done(&mut self, app: &mut App) {
        app.go_back();
        let answer = Answer::Typed(self.value.clone());
        match self.then.as_mut() {
            Some(then) => then(app, &answer),
            None => app.answer(answer),
        }
    }

    /// Bksp: the character before the cursor erased, where there is one.
    fn erase(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let mut characters: Vec<char> = self.value.chars().collect();
        characters.remove(self.cursor - 1);
        self.value = characters.into_iter().collect();
        self.cursor -= 1;
    }
}
