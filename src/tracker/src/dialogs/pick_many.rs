// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pick-many dialog: several choices toggled, then taken together. The list is the pick-many widget, which answers
//! its own keys; the dialog adds ESC and hands back the choices picked.

use crate::keybindings::{KeyClass, PickManyDialog as PickManyKeys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Page;
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::Dialog;
use crate::widgets::panels::pick_many::PickList;
use crate::widgets::{Pressed, Widget};

/// What a pick-many dialog does with the choices picked, in the options' order.
pub type PickedThen = Box<dyn FnMut(&mut App, Vec<String>)>;

/// A list where several choices can be picked at once, each marked on or off, for a setting that
/// holds a list: Up and Down move, Space turns the choice under the cursor on or off, ENTER finishes with the choices
/// picked, and ESC cancels, changing nothing.
pub struct PickManyDialog {
    title: String,
    list: PickList,
    then: PickedThen,
}

impl PickManyDialog {
    /// A list of choices under a title, the picked ones marked, handing what is picked to then on ENTER.
    pub fn new(title: &str, list: PickList, then: PickedThen) -> PickManyDialog {
        PickManyDialog {
            title: title.to_string(),
            list,
            then,
        }
    }
}

impl Page for PickManyDialog {
    fn name(&self) -> &'static str {
        "PickManyDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &PickManyKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = vec![KeyItem::of(&PickManyKeys::CLASS, &PickManyKeys::CANCEL)];
        keys.extend(self.list.keys());
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&PickManyKeys::CANCEL) {
            app.go_back();
            return;
        }
        if self.list.press(item, key) == Pressed::Finished {
            app.go_back();
            let picked = self.list.picked_in_order();
            (self.then)(app, picked);
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        Dialog::titled(
            &self.title,
            Asks::ToConfirm,
            &|inner| self.list.lines(inner),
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
