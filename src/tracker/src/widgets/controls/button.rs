// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a row of buttons, side by side or one per line.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::keybindings::ButtonRow as RowKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::screen::drawing::{cursor_text, padded, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::theme::{style_of, Role};
use crate::widgets::{PressOutcome, Widget};

const BOXED_LINES: usize = 3;
const NAME_LINE: usize = 1;
const BOTTOM_LINE: usize = 2;
const INSET: usize = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub key_name: String,
    pub label: String,
}

impl Button {
    pub fn new(key_name: &str, label: &str) -> Button {
        Button {
            key_name: key_name.to_string(),
            label: label.to_string(),
        }
    }

    fn shown_key(&self) -> String {
        if self.key_name.is_empty() {
            String::new()
        } else {
            padded(&self.key_name)
        }
    }

    fn inner_width(&self) -> usize {
        let key = self.shown_key();
        let key_gap = usize::from(!key.is_empty());
        INSET + cell_width(&key) + key_gap + cell_width(&self.label) + INSET
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonRow {
    pub buttons: Vec<Button>,
    pub selected: Option<usize>,
}

impl ButtonRow {
    pub fn new(buttons: Vec<Button>, selected: Option<usize>) -> ButtonRow {
        ButtonRow { buttons, selected }
    }

    pub fn named(names: &[&str], selected: Option<usize>) -> ButtonRow {
        let buttons = names.iter().map(|name| Button::new("", name)).collect();
        ButtonRow::new(buttons, selected)
    }

    pub fn boxed_lines(&self) -> Vec<Text> {
        self.boxed(&mut Map::default())
    }

    pub fn boxed_width(&self) -> usize {
        let boxes: usize = self
            .buttons
            .iter()
            .map(|button| button.inner_width() + BORDERS)
            .sum();
        boxes + self.buttons.len().saturating_sub(1)
    }

    pub fn stacks_at_width(&self, width: usize) -> bool {
        self.boxed_width() > width
    }

    pub fn boxed(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = vec![Text::default(); BOXED_LINES];
        let mut left = 0;
        for (index, button) in self.buttons.iter().enumerate() {
            if index > 0 {
                for line in &mut lines {
                    line.append(SPACE, style_of(Role::Plain));
                }
                left += 1;
            }
            let chosen = Some(index) == self.selected;
            self.box_button(&mut lines, button, chosen);
            let size = Size {
                width: button.inner_width() + BORDERS,
                height: BOXED_LINES,
            };
            map.add(index, Area { left, top: 0, size });
            left += size.width;
        }
        lines
    }

    pub fn stacked(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        for (index, button) in self.buttons.iter().enumerate() {
            let has_cursor = self.selected == Some(index);
            let mut line = cursor_text(has_cursor);
            let name = named(
                marks::MSG_STACKED_BUTTON,
                &[(fill::NAME, button.label.as_str().into())],
            );
            line.append(
                &name,
                style_of(if has_cursor {
                    Role::Chosen
                } else {
                    Role::Plain
                }),
            );
            let size = Size {
                width: line.cell_len(),
                height: 1,
            };
            map.add(
                index,
                Area {
                    left: 0,
                    top: index,
                    size,
                },
            );
            lines.push(line);
        }
        lines
    }

    fn box_button(&self, lines: &mut [Text], button: &Button, chosen: bool) {
        let frame = Frame::new(if chosen {
            Weight::Double
        } else {
            Weight::Light
        });
        let inner = button.inner_width();
        let plain = style_of(Role::Plain);
        lines[0].append(&frame.edge(Edge::Top, inner), plain);
        lines[NAME_LINE].append(&format!("{}{SPACE}", frame.bar()), plain);
        let key = button.shown_key();
        if !key.is_empty() {
            lines[NAME_LINE].append(&key, style_of(Role::Key));
            lines[NAME_LINE].append(SPACE, plain);
        }
        let name_role = if chosen { Role::Chosen } else { Role::Plain };
        lines[NAME_LINE].append(&button.label, style_of(name_role));
        lines[NAME_LINE].append(&format!("{SPACE}{}", frame.bar()), plain);
        lines[BOTTOM_LINE].append(&frame.edge(Edge::Bottom, inner), plain);
    }
}

const BORDERS: usize = 2;

impl Widget for ButtonRow {
    fn measure(&self, width: usize) -> Size {
        if self.stacks_at_width(width) {
            Size {
                width: width.min(self.boxed_width()),
                height: self.buttons.len(),
            }
        } else {
            Size {
                width: self.boxed_width(),
                height: BOXED_LINES,
            }
        }
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        if self.stacks_at_width(width) {
            self.stacked(map)
        } else {
            self.boxed(map)
        }
    }

    fn keys(&self) -> Vec<KeyItem> {
        vec![
            KeyItem::of(&RowKeys::CLASS, &RowKeys::SELECT),
            KeyItem::of(&RowKeys::CLASS, &RowKeys::ANSWER),
        ]
    }

    fn press(&mut self, item: &KeyItem, key: &str) -> PressOutcome {
        if item.is(&RowKeys::SELECT) {
            let count = self.buttons.len();
            self.selected = self
                .selected
                .map(|index| stepped_place(index, count, arrow_step(key)));
            return PressOutcome::Changed;
        }
        if item.is(&RowKeys::ANSWER) {
            return self
                .selected
                .map_or(PressOutcome::NotHandled, PressOutcome::Chosen);
        }
        PressOutcome::NotHandled
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::keys;

    use super::*;
    use crate::screen::drawing::BoxCharacters as Box;

    fn ok_and_cancel() -> ButtonRow {
        let (ok, cancel) = ("OK", "CANCEL");
        ButtonRow::new(vec![Button::new("", ok), Button::new("", cancel)], Some(0))
    }

    #[test]
    fn a_boxed_row_is_as_wide_as_it_says_and_its_chosen_button_double_lined() {
        let row = ok_and_cancel();
        let mut map = Map::default();
        let lines = row.boxed(&mut map);
        assert_eq!(lines.len(), BOXED_LINES);
        for line in &lines {
            assert_eq!(line.cell_len(), row.boxed_width());
        }
        assert!(lines[0].text().starts_with(Box::DOUBLE_TOP_LEFT));
        let second = map.spots()[1].area.left;
        assert_eq!(
            lines[0].text().chars().nth(second),
            Box::TOP_LEFT.chars().next()
        );
    }

    #[test]
    fn a_row_wider_than_its_room_stacks_one_button_a_line() {
        let row = ok_and_cancel();
        let mut map = Map::default();
        let narrow = row.boxed_width() - 1;
        assert!(row.stacks_at_width(narrow));
        let lines = row.draw(narrow, &mut map);
        assert_eq!(lines.len(), row.buttons.len());
        assert_eq!(row.measure(narrow).height, row.buttons.len());
        assert!(!row.stacks_at_width(row.boxed_width()));
    }

    #[test]
    fn a_row_moves_between_its_buttons_stopping_at_the_ends_and_enter_presses_the_selected_one() {
        let mut row = ok_and_cancel();
        let moving = KeyItem::of(&RowKeys::CLASS, &RowKeys::SELECT);
        let pressing = KeyItem::of(&RowKeys::CLASS, &RowKeys::ANSWER);
        let ok = 0;
        let cancel = 1;
        assert_eq!(row.press(&pressing, keys::ENTER), PressOutcome::Chosen(ok));
        row.press(&moving, keys::RIGHT);
        row.press(&moving, keys::RIGHT);
        assert_eq!(
            row.press(&pressing, keys::ENTER),
            PressOutcome::Chosen(cancel)
        );
        row.press(&moving, keys::LEFT);
        assert_eq!(row.selected, Some(ok));
    }
}
