// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page that edits one row of steps, such as a groove's cells or an arpeggiator's offsets.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::keybindings::{Binding, KeyClass, OneRowEditor as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, Direction, Step};
use crate::page_core::app::App;
use crate::page_core::page::{Drawn, Identity, Keyed, Named, Page};
use crate::page_core::typed_digits::{Digit, TypedDigits};
use crate::widgets::geometry::Size;
use crate::widgets::grids::row_grid::{GridLine, HeadingStyle, RowGrid, LABEL_WIDTH};
use crate::widgets::map::Map;
use crate::widgets::viewport::ScrollingList;
use crate::widgets::Widget;

const GRID_MARGIN: usize = 4;

#[derive(Clone, Copy)]
pub struct RowWindow {
    pub first: usize,
    pub last: usize,
    pub height: usize,
    pub step: usize,
}

pub struct RowPress<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub step: usize,
}

pub struct StepKeyEntry<R: 'static> {
    pub binding: &'static Binding,
    pub when: fn(&R, &App, usize) -> bool,
    pub action: fn(&mut R, &mut App, &RowPress<'_>),
}

pub fn on_every_step<R>(_row: &R, _app: &App, _step: usize) -> bool {
    true
}

pub trait OneRow: Identity + 'static {
    fn cell_width(&self) -> usize;
    /// The largest number either side of zero.
    fn max_value(&self) -> i64;
    fn max_steps(&self) -> usize;
    fn min_steps(&self) -> usize {
        1
    }
    fn insert(&self) -> &'static Binding;
    fn remove(&self) -> &'static Binding;
    fn steps_text(&self) -> &'static str {
        marks::MSG_STEPS_SHOWN
    }
    fn values(&self, app: &App) -> Vec<Option<i64>>;
    fn can_edit(&self, _app: &App) -> bool {
        true
    }
    /// Whether [ and ] and the digits change the values.
    fn edits_numbers(&self) -> bool {
        true
    }
    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }
    fn key_entries(&self) -> &'static [StepKeyEntry<Self>]
    where
        Self: Sized,
    {
        &[]
    }
    fn move_between_rows(&mut self, _app: &mut App, _key: &str) {}
    fn set_value(&mut self, _app: &mut App, _step: usize, _value: Option<i64>) {}
    fn add_step(&mut self, _app: &mut App, _step: usize) {}
    fn remove_step(&mut self, _app: &mut App, _step: usize) {}
    fn status_text(&self, _app: &App, _step: usize) -> String {
        String::new()
    }
    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine>;
}

pub struct OneRowEditor<R: OneRow> {
    pub row: R,
    step: usize,
    first_step: usize,
    typed: TypedDigits,
}

const DEFAULT_VALUE: i64 = 0;
const MIN_TYPED: i64 = 0;

impl<R: OneRow> OneRowEditor<R> {
    pub fn new(row: R) -> OneRowEditor<R> {
        OneRowEditor {
            row,
            step: 0,
            first_step: 0,
            typed: TypedDigits::default(),
        }
    }

    fn press_values(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        let step = self.clamp_step(app);
        if item.is(&Keys::LESS) {
            self.step_value(app, step, Step::Back);
        } else if item.is(&Keys::MORE) {
            self.step_value(app, step, Step::Forward);
        } else if item.is(&Keys::TYPE) {
            self.type_digit(app, step, key);
        } else {
            return false;
        }
        true
    }

    fn press_insert_or_remove(&mut self, app: &mut App, item: &KeyItem) -> bool {
        let step = self.clamp_step(app);
        if item.is(self.row.insert()) {
            self.row.add_step(app, step);
        } else if item.is(self.row.remove()) {
            self.row.remove_step(app, step);
            self.clamp_step(app);
        } else {
            return false;
        }
        true
    }

    fn press_own(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let step = self.clamp_step(app);
        let entries = self.row.key_entries();
        let Some(entry) = entries.iter().find(|entry| item.is(entry.binding)) else {
            return;
        };
        if (entry.when)(&self.row, app, step) {
            (entry.action)(&mut self.row, app, &RowPress { item, key, step });
        }
    }

    fn step_value(&mut self, app: &mut App, step: usize, way: Step) {
        let max_value = self.row.max_value();
        let here = self.row.values(app).get(step).copied().flatten();
        let moved = (here.unwrap_or(DEFAULT_VALUE) + way.offset()).clamp(-max_value, max_value);
        self.row.set_value(app, step, Some(moved));
    }

    fn type_digit(&mut self, app: &mut App, step: usize, key: &str) {
        let max_value = self.row.max_value();
        let here = self.row.values(app).get(step).copied().flatten();
        let in_range = |text: &String| {
            text.parse::<i64>()
                .ok()
                .filter(|typed| (MIN_TYPED..=max_value).contains(typed))
        };
        let typed = [format!("{}{key}", self.typed.text()), key.to_string()]
            .into_iter()
            .find_map(|text| in_range(&text).map(|typed| (text, typed)));
        let Some((text, number)) = typed else {
            self.typed.clear();
            return;
        };
        let extends = !self.typed.text().is_empty() && text != key;
        let digit = if extends {
            Digit::Extends
        } else {
            Digit::Begins
        };
        self.typed.record_digit(app, text, digit);
        let signed = if here.is_some_and(|value| value < 0) {
            -number
        } else {
            number
        };
        self.row.set_value(app, step, Some(signed));
    }

    fn clamp_step(&mut self, app: &App) -> usize {
        let count = self.row.values(app).len();
        self.step = self.step.min(count.saturating_sub(1));
        self.step
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.row.class(), binding)
    }

    fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = self.steps_window(count, shown).visible_items();
        (steps.start, steps.end)
    }

    fn steps_window(&self, count: usize, shown: usize) -> ScrollingList {
        ScrollingList {
            item_count: count,
            visible_count: shown,
            previous_first: self.first_step,
            cursor: self.step,
        }
    }

    fn visible_step_count(&self, width: usize) -> usize {
        ((width.saturating_sub(LABEL_WIDTH + GRID_MARGIN)) / (self.row.cell_width() + 1)).max(1)
    }

    fn steps_shown_text(&self, count: usize, first: usize, last: usize) -> String {
        if last - first >= count {
            return String::new();
        }
        let before = if first > 0 {
            marks::MSG_MORE_BEFORE
        } else {
            ""
        };
        let after = if last < count {
            marks::MSG_MORE_AFTER
        } else {
            ""
        };
        named(
            self.row.steps_text(),
            &[
                (fill::BEFORE, before.into()),
                (fill::FIRST, (first + 1).into()),
                (fill::LAST, last.into()),
                (fill::AFTER, after.into()),
            ],
        )
    }
}

impl<R: OneRow> Named for OneRowEditor<R> {
    fn name(&self) -> &'static str {
        self.row.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.row.class()
    }
}

impl<R: OneRow> Keyed for OneRowEditor<R> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        let count = self.row.values(app).len();
        self.clamp_step(app);
        let shown = self.visible_step_count(screen.width);
        self.first_step = self.steps_window(count, shown).visible_items().start;
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::BACK), self.bind(self.row.move_binding())];
        if self.row.can_edit(app) {
            if self.row.edits_numbers() {
                keys.push(self.bind(&Keys::LESS));
                keys.push(self.bind(&Keys::MORE));
                keys.push(self.bind(&Keys::TYPE));
            }
            let count = self.row.values(app).len();
            if count < self.row.max_steps() {
                keys.push(self.bind(self.row.insert()));
            }
            if count > self.row.min_steps() {
                keys.push(self.bind(self.row.remove()));
            }
            for entry in self.row.key_entries() {
                if (entry.when)(&self.row, app, self.step) {
                    keys.push(self.bind(entry.binding));
                }
            }
        }
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let count = self.row.values(app).len();
        let vertical = Direction::of_key(key).is_some_and(Direction::is_vertical);
        if item.is(&Keys::BACK) {
            app.go_back();
            return;
        }
        if item.is(self.row.move_binding()) && vertical {
            self.row.move_between_rows(app, key);
            return;
        }
        let stepped = self.row.edits_numbers() && self.press_values(app, item, key);
        if stepped || self.press_insert_or_remove(app, item) {
            return;
        }
        if item.is(self.row.move_binding()) {
            self.typed.clear();
            self.step = stepped_place(self.step, count, arrow_step(key));
            return;
        }
        self.press_own(app, item, key);
    }
}

impl<R: OneRow> Page for OneRowEditor<R> {
    fn go_to_row(&mut self, _app: &App, row: &str) {
        if let Ok(step) = row.parse() {
            self.step = step;
        }
    }

    fn resting_status(&self, app: &App) -> String {
        self.row.status_text(app, self.step)
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let step = self.step;
        let count = self.row.values(app).len();
        let shown = self.visible_step_count(width);
        let (first, last) = self.window_of_steps(count, shown);
        let steps_text = self.steps_shown_text(count, first, last);
        let heading = |text: String, style: HeadingStyle| GridLine::Heading {
            text,
            style,
            steps_text: steps_text.clone(),
        };
        let window = RowWindow {
            first,
            last,
            height,
            step,
        };
        let grid = RowGrid {
            lines: self.row.lines(app, &heading, window),
            cell_width: self.row.cell_width(),
        };
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        Drawn { lines, map }
    }

    fn identity(&self) -> &dyn Identity {
        &self.row
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.row
    }
}
