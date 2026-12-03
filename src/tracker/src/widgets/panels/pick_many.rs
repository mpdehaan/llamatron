// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list in which any number of choices can be turned on.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::keybindings::PickMany as PickKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::screen::text::Text;
use crate::widgets::controls::toggle_mark::toggle_mark;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::picker::{Picker, PickerRow};
use crate::widgets::{PressOutcome, Widget};

const VISIBLE_CHOICES: usize = 12;

pub struct PickList {
    pub options: Vec<String>,
    pub names: Vec<String>,
    pub picked: Vec<String>,
    pub cursor: usize,
}

impl PickList {
    pub fn picked_options(&self) -> Vec<String> {
        self.options
            .iter()
            .filter(|option| self.picked.contains(option))
            .cloned()
            .collect()
    }

    fn toggle(&mut self) {
        let Some(option) = self.options.get(self.cursor).cloned() else {
            return;
        };
        match self.picked.iter().position(|found| *found == option) {
            Some(index) => {
                self.picked.remove(index);
            }
            None => self.picked.push(option),
        }
    }

    fn pick_text(&self, index: usize) -> String {
        let picked = self.picked.contains(&self.options[index]);
        named(
            marks::MSG_PICKED_CHOICE,
            &[
                (fill::MARK, toggle_mark(picked).into()),
                (fill::NAME, self.names[index].as_str().into()),
            ],
        )
    }

    pub fn lines(&self, width: usize) -> Vec<Text> {
        let rows = (0..self.options.len())
            .map(|index| PickerRow::plain(self.pick_text(index)))
            .collect();
        let picker = Picker {
            rows,
            cursor: self.cursor,
            visible_count: VISIBLE_CHOICES,
        };
        picker.lines(width)
    }
}

impl Widget for PickList {
    fn measure(&self, width: usize) -> Size {
        let lines = self.lines(width);
        Size {
            width: lines.iter().map(Text::cell_len).max().unwrap_or(0),
            height: lines.len(),
        }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }

    fn keys(&self) -> Vec<KeyItem> {
        vec![
            KeyItem::of(&PickKeys::CLASS, &PickKeys::MOVE),
            KeyItem::of(&PickKeys::CLASS, &PickKeys::FLIP),
            KeyItem::of(&PickKeys::CLASS, &PickKeys::DONE),
        ]
    }

    fn press(&mut self, item: &KeyItem, key: &str) -> PressOutcome {
        if item.is(&PickKeys::MOVE) {
            self.cursor = stepped_place(self.cursor, self.options.len(), arrow_step(key));
            return PressOutcome::Changed;
        }
        if item.is(&PickKeys::FLIP) {
            self.toggle();
            return PressOutcome::Changed;
        }
        if item.is(&PickKeys::DONE) {
            return PressOutcome::Finished;
        }
        PressOutcome::NotHandled
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::keys;

    use super::*;

    #[test]
    fn space_turns_choices_over_and_enter_finishes_with_them_in_the_lists_order() {
        let first_name = "plasma";
        let second_name = "spectrum";
        let third_name = "cycle";
        let names: Vec<String> = [first_name, second_name, third_name]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let mut list = PickList {
            options: names.clone(),
            names: names.clone(),
            picked: Vec::new(),
            cursor: 0,
        };
        let moving = KeyItem::of(&PickKeys::CLASS, &PickKeys::MOVE);
        let flipping = KeyItem::of(&PickKeys::CLASS, &PickKeys::FLIP);
        let finishing = KeyItem::of(&PickKeys::CLASS, &PickKeys::DONE);
        list.press(&moving, keys::DOWN);
        list.press(&moving, keys::DOWN);
        list.press(&flipping, keys::SPACE);
        list.press(&moving, keys::UP);
        list.press(&moving, keys::UP);
        list.press(&flipping, keys::SPACE);
        let first = 0;
        let third = 2;
        assert_eq!(
            list.picked_options(),
            [names[first].clone(), names[third].clone()]
        );
        assert_eq!(list.press(&finishing, keys::ENTER), PressOutcome::Finished);
    }
}
