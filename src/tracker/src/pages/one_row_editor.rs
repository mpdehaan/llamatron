// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the one-row editors share: a row of numbers either side of zero, one to a step, edited under a cursor that Left and Right move, [ and ]
//! and Up and Down changing the cursor's number, digits typing one, a row wider than the screen scrolling sideways.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::keybindings::{Binding, KeyClass, OneRowEditor as Keys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::{Drawn, Duration, Keyed, Page};
use crate::ui::stepping::{arrow_step, stepped_place, Direction, Step};
use crate::ui::themes::Color;
use crate::widgets::geometry::Size;
use crate::widgets::grids::row_grid::{GridLine, HeadingLook, RowGrid, LABEL_WIDTH};
use crate::widgets::map::Map;
use crate::widgets::viewport::Follow;
use crate::widgets::viewport::Window;
use crate::widgets::Widget;

/// The room kept beside the grid.
const GRID_MARGIN: usize = 4;

/// The part of a one-row editor's grid on screen: its first step and the step it ends before, the lines it has, and the
/// step the cursor is on.
#[derive(Clone, Copy)]
pub struct RowWindow {
    pub first: usize,
    pub last: usize,
    pub height: usize,
    pub step: usize,
}

/// A key pressed on a one-row editor's row: its binding, the key as typed, and the step the cursor is on.
pub struct RowPress<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub step: usize,
}

/// One of a one-row editor's row's own keys: its binding, the steps it is offered on, and what it does there.
pub struct StepOffer<R: 'static> {
    pub binding: &'static Binding,
    pub on: fn(&R, &App, usize) -> bool,
    pub act: fn(&mut R, &mut App, &RowPress<'_>),
}

/// A key offered on every step.
pub fn on_every_step<R>(_row: &R, _app: &App, _step: usize) -> bool {
    true
}

/// What a one-row editor says of itself.
pub trait OneRow: 'static {
    /// Keep showing the same thing after a step renamed it, and say whether the thing is still in the set (the page's own).
    fn follow_renames(&mut self, _renames: &crate::history::Renames) {}
    fn still_exists(&self, _app: &App) -> bool {
        true
    }

    fn name(&self) -> &'static str;
    fn class(&self) -> &'static KeyClass;
    fn crumbs(&self, app: &App) -> Vec<String>;
    fn caption(&self, app: &App) -> String;
    fn theme(&self) -> Option<Color>;
    /// How wide a cell is drawn, the largest number either side of zero, and how long the row can be.
    fn cell_width(&self) -> usize;
    fn most(&self) -> i64;
    fn most_steps(&self) -> usize;
    fn fewest_steps(&self) -> usize {
        1
    }
    /// Its own bindings for inserting and removing a step.
    fn insert(&self) -> &'static Binding;
    fn remove(&self) -> &'static Binding;
    /// The words for which steps are on screen.
    fn steps_shown(&self) -> &'static str {
        marks::MSG_STEPS_SHOWN
    }
    fn values(&self, app: &App) -> Vec<Option<i64>>;
    fn can_edit(&self, _app: &App) -> bool {
        true
    }
    /// Whether [ and ] and typing change the value under the cursor, as they do in a row of numbers.
    fn steps_values(&self) -> bool {
        true
    }
    /// The binding that moves the cursor along the row.
    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }
    /// The row's own keys, each with the steps it is offered on and what it does there.
    fn offers(&self) -> &'static [StepOffer<Self>]
    where
        Self: Sized,
    {
        &[]
    }
    /// Up or Down, where the row's move binding has them, among the rows each step holds.
    fn move_between_rows(&mut self, _app: &mut App, _key: &str) {}
    /// Store a value on a step, for a row whose values the editor steps and types (steps_values); insert a step before
    /// one, and remove one, from the row's insert and remove keys.
    fn set_value(&mut self, _app: &mut App, _step: usize, _value: Option<i64>) {}
    fn add_step(&mut self, _app: &mut App, _step: usize) {}
    fn remove_step_here(&mut self, _app: &mut App, _step: usize) {}
    /// What the status line says while nothing else is said, the cursor on a step.
    fn resting(&self, _app: &App, _step: usize) -> String {
        String::new()
    }
    /// The grid's lines in the window on screen.
    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingLook) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine>;
}

pub struct OneRowEditor<R: OneRow> {
    pub row: R,
    /// The cursor's step and the first step shown, which the layout step keeps in range.
    step: usize,
    first_step: usize,
    /// The digits typed into the cursor's cell, so that a second digit makes a number with the first.
    typed: String,
}

/// What a step with no value counts as when a key steps it, and the lowest number digits type, the sign kept from the
/// number already there.
const NO_VALUE_COUNTS_AS: i64 = 0;
const LOWEST_TYPED: i64 = 0;

impl<R: OneRow> OneRowEditor<R> {
    pub fn new(row: R) -> OneRowEditor<R> {
        OneRowEditor {
            row,
            step: 0,
            first_step: 0,
            typed: String::new(),
        }
    }

    /// Do what the keys of a row of numbers do, and say whether the key was one: [ and ] make the cursor's number one less or
    /// one more, stopping at the largest either side of zero; digits build up a number, keeping its sign, a second digit one
    /// undo step with the first.
    fn press_values(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        let step = self.keep_step(app);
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

    /// The row's insert or remove key: a step inserted before the cursor's, or the cursor's removed; says whether the
    /// key was one.
    fn press_insert_or_remove(&mut self, app: &mut App, item: &KeyItem) -> bool {
        let step = self.keep_step(app);
        if item.is(self.row.insert()) {
            self.row.add_step(app, step);
        } else if item.is(self.row.remove()) {
            self.row.remove_step_here(app, step);
            self.keep_step(app);
        } else {
            return false;
        }
        true
    }

    /// One of the row's own keys, where the cursor's step offers it.
    fn press_own(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let step = self.keep_step(app);
        let offers = self.row.offers();
        let Some(offer) = offers.iter().find(|offer| item.is(offer.binding)) else {
            return;
        };
        if (offer.on)(&self.row, app, step) {
            (offer.act)(&mut self.row, app, &RowPress { item, key, step });
        }
    }

    /// [ or ]: the number on a step one less or one more, stopping at the largest either side of zero.
    fn step_value(&mut self, app: &mut App, step: usize, way: Step) {
        let most = self.row.most();
        let here = self.row.values(app).get(step).copied().flatten();
        let moved = (here.unwrap_or(NO_VALUE_COUNTS_AS) + way.offset()).clamp(-most, most);
        self.row.set_value(app, step, Some(moved));
    }

    /// A digit typed on a step: added to what was typed, or the digit alone where that is out of range, keeping the step's
    /// sign, a second digit one undo step with the first.
    fn type_digit(&mut self, app: &mut App, step: usize, key: &str) {
        let most = self.row.most();
        let here = self.row.values(app).get(step).copied().flatten();
        let in_range = |text: &String| {
            text.parse::<i64>()
                .ok()
                .filter(|typed| (LOWEST_TYPED..=most).contains(typed))
        };
        let typed = [format!("{}{key}", self.typed), key.to_string()]
            .into_iter()
            .find_map(|text| in_range(&text).map(|typed| (text, typed)));
        let Some((text, number)) = typed else {
            self.typed.clear();
            return;
        };
        if !self.typed.is_empty() && text != key {
            app.document.continue_edit();
        }
        self.typed = text;
        let signed = if here.is_some_and(|value| value < 0) {
            -number
        } else {
            number
        };
        self.row.set_value(app, step, Some(signed));
    }

    fn keep_step(&mut self, app: &App) -> usize {
        let count = self.row.values(app).len();
        self.step = self.step.min(count.saturating_sub(1));
        self.step
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.row.class(), binding)
    }

    /// The first and last steps shown, from the first the layout settled on, the cursor's step among them.
    fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = self.steps_window(count, shown).shown(Follow::LeastScroll);
        (steps.start, steps.end)
    }

    /// The window of steps a width shows, from the first step shown, keeping the cursor's step in it.
    fn steps_window(&self, count: usize, shown: usize) -> Window {
        Window {
            count,
            room: shown,
            start: self.first_step,
            important: self.step,
        }
    }

    /// How many steps a width has room for beside the row's label.
    fn steps_room(&self, width: usize) -> usize {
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
            self.row.steps_shown(),
            &[
                (fill::BEFORE, before.into()),
                (fill::FIRST, (first + 1).into()),
                (fill::LAST, last.into()),
                (fill::AFTER, after.into()),
            ],
        )
    }
}

impl<R: OneRow> Keyed for OneRowEditor<R> {
    fn name(&self) -> &'static str {
        self.row.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.row.class()
    }

    /// The cursor's step kept on the row as it shrinks, and the steps shown scrolled to keep it in sight.
    fn lay_out(&mut self, app: &App, screen: Size) {
        let count = self.row.values(app).len();
        self.keep_step(app);
        let shown = self.steps_room(screen.width);
        self.first_step = self
            .steps_window(count, shown)
            .shown(Follow::LeastScroll)
            .start;
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::BACK), self.bind(self.row.move_binding())];
        if self.row.can_edit(app) {
            if self.row.steps_values() {
                keys.push(self.bind(&Keys::LESS));
                keys.push(self.bind(&Keys::MORE));
                keys.push(self.bind(&Keys::TYPE));
            }
            let count = self.row.values(app).len();
            if count < self.row.most_steps() {
                keys.push(self.bind(self.row.insert()));
            }
            if count > self.row.fewest_steps() {
                keys.push(self.bind(self.row.remove()));
            }
            for offer in self.row.offers() {
                if (offer.on)(&self.row, app, self.step) {
                    keys.push(self.bind(offer.binding));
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
        let stepped = self.row.steps_values() && self.press_values(app, item, key);
        if stepped || self.press_insert_or_remove(app, item) {
            return;
        }
        if item.is(self.row.move_binding()) {
            self.typed.clear();
            // A row with no steps left has nowhere to move to.
            self.step = stepped_place(self.step, count, arrow_step(key));
            return;
        }
        self.press_own(app, item, key);
    }
}

impl<R: OneRow> Page for OneRowEditor<R> {
    /// A dialog's answer puts the cursor on a step.
    fn go_to_row(&mut self, _app: &App, row: &str) {
        if let Ok(step) = row.parse() {
            self.step = step;
        }
    }

    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        self.row.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.row.still_exists(app)
    }

    fn resting_status(&self, app: &App) -> String {
        self.row.resting(app, self.step)
    }

    /// The row's grid, with the map of it, the cursor's cell among it.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let step = self.step;
        let count = self.row.values(app).len();
        let shown = self.steps_room(width);
        let (first, last) = self.window_of_steps(count, shown);
        let steps_shown = self.steps_shown_text(count, first, last);
        let heading = |text: String, look: HeadingLook| GridLine::Heading {
            text,
            look,
            steps_shown: steps_shown.clone(),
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

    fn crumbs(&self, app: &App) -> Vec<String> {
        self.row.crumbs(app)
    }

    fn caption(&self, app: &App) -> String {
        self.row.caption(app)
    }

    fn theme(&self) -> Option<Color> {
        self.row.theme()
    }

    fn duration(&self, _app: &App) -> Duration {
        Duration::Nothing
    }
}
