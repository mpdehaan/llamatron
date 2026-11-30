// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pick many: a list of choices each turned on or off, Up and Down moving, Space turning the choice under the cursor
//! over, and ENTER finishing with the choices picked, in the list's order.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::keybindings::PickMany as PickKeys;
use crate::ui::keys::KeyItem;
use crate::ui::stepping::{arrow_step, stepped_place};
use crate::ui::text::Text;
use crate::widgets::controls::toggle::Toggle;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::picker::Picker;
use crate::widgets::panels::picker::PickerRow;
use crate::widgets::{Pressed, Widget};

/// How many choices the list shows at once, scrolling to keep the cursor's in view.
const SHOWN_PICKS: usize = 12;

/// Choices each on or off: their values, the names they are shown by, the values picked, and the cursor's place.
pub struct PickList {
    pub options: Vec<String>,
    pub names: Vec<String>,
    pub picked: Vec<String>,
    pub cursor: usize,
}

impl PickList {
    /// The values picked, in the list's order.
    pub fn picked_in_order(&self) -> Vec<String> {
        self.options
            .iter()
            .filter(|option| self.picked.contains(option))
            .cloned()
            .collect()
    }

    /// The choice under the cursor turned on where off and off where on.
    fn flip(&mut self) {
        let Some(option) = self.options.get(self.cursor).cloned() else {
            return;
        };
        match self.picked.iter().position(|found| *found == option) {
            Some(place) => {
                self.picked.remove(place);
            }
            None => self.picked.push(option),
        }
    }

    /// A choice's text: its toggle, on where picked, and its name.
    fn pick_text(&self, place: usize) -> String {
        let toggle = Toggle {
            on: self.picked.contains(&self.options[place]),
        };
        named(
            marks::MSG_PICKED_CHOICE,
            &[
                (fill::MARK, toggle.shown().into()),
                (fill::NAME, self.names[place].as_str().into()),
            ],
        )
    }

    /// The rows around the cursor, each its mark of being picked and its name.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let rows = (0..self.options.len())
            .map(|place| PickerRow::plain(self.pick_text(place)))
            .collect();
        let picker = Picker {
            rows,
            cursor: self.cursor,
            room: SHOWN_PICKS,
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
            KeyItem::of(&PickKeys::CLASS, &PickKeys::MOVE).wanting_key(),
            KeyItem::of(&PickKeys::CLASS, &PickKeys::FLIP),
            KeyItem::of(&PickKeys::CLASS, &PickKeys::DONE),
        ]
    }

    /// Up and Down move, stopping at both ends, Space turns the choice under the cursor over, and ENTER finishes.
    fn press(&mut self, item: &KeyItem, key: &str) -> Pressed {
        if item.is(&PickKeys::MOVE) {
            self.cursor = stepped_place(self.cursor, self.options.len(), arrow_step(key));
            return Pressed::Moved;
        }
        if item.is(&PickKeys::FLIP) {
            self.flip();
            return Pressed::Moved;
        }
        if item.is(&PickKeys::DONE) {
            return Pressed::Finished;
        }
        Pressed::Passed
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
            list.picked_in_order(),
            [names[first].clone(), names[third].clone()]
        );
        assert_eq!(list.press(&finishing, keys::ENTER), Pressed::Finished);
    }
}
