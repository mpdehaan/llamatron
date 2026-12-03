// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pick-many dialog: several choices toggled, then taken together. The list is the pick-many widget, which answers
//! its own keys; the dialog adds ESC and hands the choices picked back to the page that opened it.

use crate::dialogs::Answer;
use crate::keybindings::{KeyClass, PickManyDialog as PickManyKeys};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::pick_many::PickList;
use crate::widgets::{PressOutcome, Widget};

/// A list where several choices can be picked at once, each marked on or off, for a setting that
/// holds a list: Up and Down move, Space turns the choice under the cursor on or off, ENTER finishes with the choices
/// picked, and ESC cancels, changing nothing.
pub struct PickManyDialog {
    title: String,
    list: PickList,
}

impl PickManyDialog {
    /// A list of choices under a title, the picked ones marked, handing what is picked back on ENTER, in the options'
    /// order.
    pub fn new(title: &str, list: PickList) -> PickManyDialog {
        PickManyDialog {
            title: title.to_string(),
            list,
        }
    }
}

impl Named for PickManyDialog {
    fn name(&self) -> &'static str {
        "PickManyDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &PickManyKeys::CLASS
    }
}

impl Keyed for PickManyDialog {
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
        if self.list.press(item, key) == PressOutcome::Finished {
            app.go_back();
            let picked = self.list.picked_options();
            app.answer(Answer::Picked(picked));
        }
    }
}

impl Dialog for PickManyDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(
            &self.title,
            TitleKind::Confirm,
            &|inner| self.list.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}
