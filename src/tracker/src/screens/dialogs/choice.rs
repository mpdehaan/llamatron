// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choice dialog: a list to pick from, searched as a person types.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use super::{Answer, Then, SHOWN_CHOICES};
use crate::app::App;
use crate::drawing::{cursor_mark, fit, Style, SPACE};
use crate::keybindings::{ChoiceDialog as ChoiceKeys, KeyClass};
use crate::keys::KeyItem;
use crate::page::Page;
use crate::stepping::{arrow_step, stepped_place};
use crate::text::cell_width;
use crate::text::Text;
use crate::widgets::dialog::Asks;
use crate::widgets::dialog::Dialog;
use crate::widgets::viewport::Window;

/// A list to pick one choice from, which typing searches, a choice under a heading's place passed over.
pub struct ChoiceDialog {
    pub title: String,
    pub options: Vec<String>,
    pub headings: Vec<usize>,
    pub current: usize,
    pub typed: String,
    pub then: Option<Then>,
}

impl ChoiceDialog {
    /// A choice dialog opened on a choice, its answer handed back to the page that opened it.
    pub fn new(title: &str, options: Vec<String>, current: usize) -> ChoiceDialog {
        let current = current.min(options.len().saturating_sub(1));
        ChoiceDialog {
            title: title.to_string(),
            options,
            headings: Vec::new(),
            current,
            typed: String::new(),
            then: None,
        }
    }

    /// The places of the choices the search matches, the headings left out.
    pub(crate) fn matches(&self) -> Vec<usize> {
        let wanted = self.typed.to_lowercase();
        (0..self.options.len())
            .filter(|place| {
                self.options[*place].to_lowercase().contains(&wanted)
                    && !self.headings.contains(place)
            })
            .collect()
    }

    /// The places the list shows: the matches while searching, and every choice with its headings otherwise.
    fn shown_places(&self) -> Vec<usize> {
        if !self.typed.is_empty() || self.headings.is_empty() {
            return self.matches();
        }
        (0..self.options.len()).collect()
    }

    /// Up or Down among the choices the search keeps, the first where the cursor is on none.
    fn move_cursor(&mut self, key: &str) {
        let matches = self.matches();
        if matches.is_empty() {
            return;
        }
        match matches.iter().position(|place| *place == self.current) {
            None => self.current = matches[0],
            Some(place) => {
                let moved = stepped_place(place, matches.len(), arrow_step(key));
                self.current = matches[moved];
            }
        }
    }

    /// ENTER on a choice the search keeps: the dialog closed and the choice handed back.
    fn choose(&mut self, app: &mut App) {
        if !self.matches().contains(&self.current) {
            return;
        }
        app.go_back();
        let answer = Answer::Chosen(self.current);
        match self.then.as_mut() {
            Some(then) => then(app, &answer),
            None => app.answer(answer),
        }
    }

    /// A character typed into the search, Space as a space.
    fn type_key(&mut self, key: &str) {
        let character = if key == llamatron_names::keys::SPACE {
            SPACE
        } else {
            key
        };
        self.typed.push_str(character);
        self.settle();
    }

    /// Keep the cursor on a match, the first where it is on none.
    fn settle(&mut self) {
        let matches = self.matches();
        if !matches.is_empty() && !matches.contains(&self.current) {
            self.current = matches[0];
        }
    }

    /// The search completed as far as every match agrees.
    fn completed(&self) -> String {
        let names: Vec<&String> = self
            .matches()
            .iter()
            .map(|place| &self.options[*place])
            .collect();
        let typed = self.typed.to_lowercase();
        if names.is_empty()
            || !names
                .iter()
                .all(|name| name.to_lowercase().starts_with(&typed))
        {
            return self.typed.clone();
        }
        let first: Vec<char> = names[0].chars().collect();
        let mut length = cell_width(&self.typed);
        while length < first.len() {
            let longer: String = first[..length + 1]
                .iter()
                .collect::<String>()
                .to_lowercase();
            if !names
                .iter()
                .all(|name| name.to_lowercase().starts_with(&longer))
            {
                break;
            }
            length += 1;
        }
        first[..length].iter().collect()
    }

    /// The list's lines: what is typed while searching, then the choices around the cursor.
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = Vec::new();
        if !self.typed.is_empty() {
            let shown = named(
                marks::MSG_SEARCH_SHOWN,
                &[(fill::TEXT, self.typed.as_str().into())],
            );
            lines.push(Text::styled(
                &fit(&format!("{SPACE}{shown}"), width),
                Style::DIM,
            ));
        }
        let shown = self.shown_places();
        let matches = self.matches();
        let at = if matches.contains(&self.current) {
            shown
                .iter()
                .position(|place| *place == self.current)
                .unwrap_or(0)
        } else {
            0
        };
        for place in &shown[Window::centered_on(shown.len(), at, SHOWN_CHOICES)] {
            let text = fit(
                &format!(
                    "{}{}",
                    cursor_mark(*place == self.current),
                    self.options[*place]
                ),
                width,
            );
            let style = if self.headings.contains(place) {
                Style::DIM
            } else {
                Style::PLAIN
            };
            lines.push(Text::styled(&text, style));
        }
        lines
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&ChoiceKeys::CLASS, binding)
    }
}

impl Page for ChoiceDialog {
    fn name(&self) -> &'static str {
        "ChoiceDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &ChoiceKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = vec![
            Self::bind(&ChoiceKeys::CANCEL),
            Self::bind(&ChoiceKeys::MOVE).wanting_key(),
            Self::bind(&ChoiceKeys::CHOOSE),
            Self::bind(&ChoiceKeys::SEARCH).wanting_key(),
        ];
        if !self.typed.is_empty() {
            keys.push(Self::bind(&ChoiceKeys::ERASE));
            keys.push(Self::bind(&ChoiceKeys::COMPLETE));
        }
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ChoiceKeys::CANCEL) {
            app.go_back();
        } else if item.is(&ChoiceKeys::MOVE) {
            self.move_cursor(key);
        } else if item.is(&ChoiceKeys::CHOOSE) {
            self.choose(app);
        } else if item.is(&ChoiceKeys::SEARCH) {
            self.type_key(key);
        } else if item.is(&ChoiceKeys::ERASE) {
            self.typed.pop();
            self.settle();
        } else if item.is(&ChoiceKeys::COMPLETE) {
            self.typed = self.completed();
            self.settle();
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::keys::in_order(self.class(), self.keys(app));
        Dialog::titled(
            &self.title,
            Asks::ToConfirm,
            &|inner| self.lines(inner),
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

    fn takes_text(&self) -> bool {
        true
    }

    fn type_text(&mut self, _app: &mut App, character: char) {
        self.typed.push(character);
        self.settle();
    }
}
