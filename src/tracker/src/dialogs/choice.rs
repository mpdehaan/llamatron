// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choice dialog: a list to pick from, searched as a person types. The list is the picker widget, which answers its
//! own keys; the dialog adds ESC and hands back the choice.

use super::{Answer, Then};
use crate::keybindings::{ChoiceDialog as ChoiceKeys, KeyClass};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;
use crate::widgets::panels::picker::ChoiceList;
use crate::widgets::{Pressed, Widget};

/// A list to pick one choice from, which typing searches, a choice under a heading's place passed over.
pub struct ChoiceDialog {
    pub title: String,
    pub list: ChoiceList,
    pub then: Option<Then>,
}

impl ChoiceDialog {
    /// A choice dialog opened on a choice, its answer handed back to the page that opened it.
    pub fn new(title: &str, options: Vec<String>, current: usize) -> ChoiceDialog {
        ChoiceDialog {
            title: title.to_string(),
            list: ChoiceList::new(options, current),
            then: None,
        }
    }

    /// The dialog closed and a choice handed back.
    fn choose(&mut self, app: &mut App, chosen: usize) {
        app.go_back();
        let answer = Answer::Chosen(chosen);
        match self.then.as_mut() {
            Some(then) => then(app, &answer),
            None => app.answer(answer),
        }
    }

    /// The list's lines: what is typed while searching, then the choices around the cursor.
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        self.list.lines(width)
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
        let mut keys = vec![KeyItem::of(&ChoiceKeys::CLASS, &ChoiceKeys::CANCEL)];
        keys.extend(self.list.keys());
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ChoiceKeys::CANCEL) {
            app.go_back();
            return;
        }
        if let Pressed::Chose(chosen) = self.list.press(item, key) {
            self.choose(app, chosen);
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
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
        self.list.type_key(&character.to_string());
    }
}
