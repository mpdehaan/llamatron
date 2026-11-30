// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pick-many dialog: several choices toggled, then taken together.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::app::App;
use crate::drawing::{cursor_mark, fit};
use crate::keybindings::{KeyClass, PickManyDialog as PickManyKeys};
use crate::keys::KeyItem;
use crate::page::Page;
use crate::stepping::{arrow_step, stepped_place};
use crate::text::Text;
use crate::widgets::dialog::Asks;
use crate::widgets::dialog::Dialog;
use crate::widgets::viewport::Window;

/// What a pick-many dialog does with the choices picked, in the options' order.
pub type PickedThen = Box<dyn FnMut(&mut App, Vec<String>)>;

/// How many options a pick-many dialog shows at once, the list scrolling to keep the cursor's in view.
const SHOWN_PICKS: usize = 12;

/// A list where several choices can be picked at once, each marked on or off, for a setting that
/// holds a list: Up and Down move, Space turns the choice under the cursor on or off, ENTER finishes with the choices
/// picked, and ESC cancels, changing nothing.
pub struct PickManyDialog {
    title: String,
    options: Vec<String>,
    names: Vec<String>,
    picked: Vec<String>,
    cursor: usize,
    then: PickedThen,
}

impl PickManyDialog {
    /// The list of options, each shown by its name, the picked ones marked, handing what is picked to then on ENTER.
    pub fn new(
        title: &str,
        options: Vec<String>,
        names: Vec<String>,
        picked: Vec<String>,
        then: PickedThen,
    ) -> PickManyDialog {
        PickManyDialog {
            title: title.to_string(),
            options,
            names,
            picked,
            cursor: 0,
            then,
        }
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&PickManyKeys::CLASS, binding)
    }

    /// The rows around the cursor, each its mark of being picked and its name.
    fn lines(&self, width: usize) -> Vec<Text> {
        let count = self.options.len();
        Window::centered_on(count, self.cursor, SHOWN_PICKS)
            .map(|place| {
                let mark = if self.picked.contains(&self.options[place]) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_FIELD_TOGGLE_OFF
                };
                let text = named(
                    marks::MSG_PICKED_CHOICE,
                    &[
                        (fill::MARK, mark.into()),
                        (fill::NAME, self.names[place].as_str().into()),
                    ],
                );
                Text::plain(&fit(
                    &format!("{}{text}", cursor_mark(place == self.cursor)),
                    width,
                ))
            })
            .collect()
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
        vec![
            Self::bind(&PickManyKeys::CANCEL),
            Self::bind(&PickManyKeys::MOVE).wanting_key(),
            Self::bind(&PickManyKeys::FLIP),
            Self::bind(&PickManyKeys::DONE),
        ]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&PickManyKeys::CANCEL) {
            app.go_back();
        } else if item.is(&PickManyKeys::MOVE) {
            self.cursor = stepped_place(self.cursor, self.options.len(), arrow_step(key));
        } else if item.is(&PickManyKeys::FLIP) {
            let option = self.options[self.cursor].clone();
            match self.picked.iter().position(|found| *found == option) {
                Some(place) => {
                    self.picked.remove(place);
                }
                None => self.picked.push(option),
            }
        } else if item.is(&PickManyKeys::DONE) {
            app.go_back();
            let picked: Vec<String> = self
                .options
                .iter()
                .filter(|option| self.picked.contains(option))
                .cloned()
                .collect();
            (self.then)(app, picked);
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
}
