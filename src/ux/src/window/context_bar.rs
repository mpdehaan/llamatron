// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The context bar under the top bar as the window describes it, and the keys on it.

use std::ops::Range;

use llamatron_math::constants::units::PAIR;
use llamatron_model::commands::bars::LEGEND_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::open_pages::ContextCell;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::page_opening::{PageOpener, PageOpening};
use llamatron_strings::text::window::MSG_WINDOW_HOME;

use crate::description::button_bar::{action_button, bar_buttons, UiBarButton};
use crate::description::context_bar::UiContextBarDescription;
use crate::looks::context_bar::{cell_of, describe_places};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// The llama's place on the bar, before every cell.
const LLAMA_PLACE: usize = 0;

impl UiContextBarDescription {
    /// The places of the two columns of buttons at the right end.
    fn columns(&self) -> [Range<usize>; PAIR] {
        let first = LLAMA_PLACE + 1 + self.places.len();
        let between = first + self.midi_buttons.len();
        [first..between, between..between + self.squares.len()]
    }

    fn last_place(&self) -> usize {
        let [_, squares] = self.columns();
        squares.end.saturating_sub(1)
    }

    /// The places that are one above another where a place is: those of its column, or itself alone.
    fn stack_at(&self, at: usize) -> Range<usize> {
        self.columns().into_iter().find(|column| column.contains(&at)).unwrap_or(at..at + 1)
    }

    /// Left and Right pass a column as one place, on its upper button, and Up and Down go along it.
    fn place_beside(&self, at: usize, key: Key) -> Option<usize> {
        let stack = self.stack_at(at);
        match key {
            Key::Left => Some(self.stack_at(stack.start.checked_sub(1)?).start),
            Key::Right => Some(stack.end).filter(|place| *place <= self.last_place()),
            Key::Up => at.checked_sub(1).filter(|place| stack.contains(place)),
            Key::Down => Some(at + 1).filter(|place| stack.contains(place)),
            _ => None,
        }
    }

    fn button_at(&self, at: usize) -> Option<&UiBarButton> {
        let [first, _] = self.columns();
        self.midi_buttons.iter().chain(&self.squares).nth(at.checked_sub(first.start)?)
    }
}

impl UiWindow {
    pub(crate) fn context_bar(&self) -> UiContextBarDescription {
        let navigation = &self.session.navigation;
        let dispatcher = self.dispatcher();
        let mut bar = UiContextBarDescription {
            visit: navigation.trail().top().id,
            llama: action_button(&dispatcher, Command::BackToArrange),
            llama_word: MSG_WINDOW_HOME.to_string(),
            is_on_arrange: *self.page_address() == PageAddress::Arrange,
            places: describe_places(navigation.trail(), self.session.document.scope()),
            midi_buttons: self.midi_buttons(&dispatcher),
            squares: bar_buttons(&dispatcher, &[LEGEND_BUTTONS]),
            cursor: None,
        };
        bar.cursor = (navigation.region() == KeyRegion::ContextBar)
            .then(|| navigation.bar_cursor(KeyRegion::ContextBar).min(bar.last_place()));
        bar
    }

    pub(in crate::window) fn context_cell(&self, target: UiTargetId) -> Option<ContextCell> {
        cell_of(self.session.navigation.trail(), self.session.document.scope(), target)
    }

    pub(in crate::window) fn open_context_cell(&mut self, cell: ContextCell) {
        self.open_as(PageOpening::new(cell.address, PageOpener::ContextCell));
    }

    /// The cursor goes to the cell of the page shown, or to the llama where it has none.
    pub(in crate::window) fn enter_context_bar(&mut self) {
        let shown = self.context_bar().places.iter().position(|cell| cell.is_shown);
        let place = shown.map_or(LLAMA_PLACE, |at| LLAMA_PLACE + 1 + at);
        self.session.navigation.set_bar_cursor(KeyRegion::ContextBar, place);
        self.session.navigation.give_keys(KeyRegion::ContextBar);
    }

    pub(in crate::window) fn press_on_context_bar(&mut self, key: Key) {
        let bar = self.context_bar();
        let Some(at) = bar.cursor else {
            return;
        };
        if let Some(beside) = bar.place_beside(at, key) {
            self.session.navigation.set_bar_cursor(KeyRegion::ContextBar, beside);
            return;
        }
        match key {
            Key::Up => self.session.navigation.give_keys(KeyRegion::TopBar),
            Key::Down => self.session.navigation.give_keys(KeyRegion::Page),
            Key::Enter => self.press_context_place(&bar, at),
            _ => {}
        }
    }

    fn press_context_place(&mut self, bar: &UiContextBarDescription, at: usize) {
        if at == LLAMA_PLACE {
            return self.act(Command::BackToArrange);
        }
        if let Some(button) = bar.button_at(at) {
            return self.act(button.action);
        }
        let target = bar.places.get(at - 1).map(|cell| cell.target);
        if let Some(cell) = target.and_then(|target| self.context_cell(target)) {
            self.open_context_cell(cell);
        }
    }
}
