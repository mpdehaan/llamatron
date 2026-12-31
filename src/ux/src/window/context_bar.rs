// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The context bar at the foot of the glass as the window describes it, and the keys on it.

use llamatron_model::commands::bars::LEGEND_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::open_pages::ContextCell;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::page_opening::{PageOpener, PageOpening};
use llamatron_strings::text::window::MSG_WINDOW_HOME;

use crate::description::button_bar::{action_button, bar_buttons};
use crate::description::context_bar::UiContextBarDescription;
use crate::looks::context_bar::{cell_of, describe_places};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// The llama's place on the bar, before every cell.
const LLAMA_PLACE: usize = 0;

impl UiContextBarDescription {
    fn first_square(&self) -> usize {
        LLAMA_PLACE + 1 + self.places.len()
    }

    fn last_place(&self) -> usize {
        (self.first_square() + self.squares.len()).saturating_sub(1)
    }

    /// The llama and the cells are in a row and the squares are a column at its end, so that Left and Right pass the
    /// squares as one place, on the upper one, and Up and Down go along them.
    fn place_beside(&self, at: usize, key: Key) -> Option<usize> {
        let first_square = self.first_square();
        let is_on_square = at >= first_square;
        match key {
            Key::Left if at > LLAMA_PLACE => Some(at.min(first_square) - 1),
            Key::Right if !is_on_square && at < self.last_place() => Some(at + 1),
            Key::Up if at > first_square => Some(at - 1),
            Key::Down if is_on_square && at < self.last_place() => Some(at + 1),
            _ => None,
        }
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
            Key::Up => self.leave_context_bar(),
            Key::Enter => self.press_context_place(&bar, at),
            _ => {}
        }
    }

    /// Up goes to what is over the bar: the page's own buttons, where it has any, else the page.
    fn leave_context_bar(&mut self) {
        let has_buttons = !self.bar_actions(KeyRegion::PageButtons).is_empty();
        let above = if has_buttons { KeyRegion::PageButtons } else { KeyRegion::Page };
        self.session.navigation.give_keys(above);
    }

    fn press_context_place(&mut self, bar: &UiContextBarDescription, at: usize) {
        if at == LLAMA_PLACE {
            return self.act(Command::BackToArrange);
        }
        let square = at.checked_sub(bar.first_square()).and_then(|at| bar.squares.get(at));
        if let Some(square) = square {
            return self.act(square.action);
        }
        let target = bar.places.get(at - 1).map(|cell| cell.target);
        if let Some(cell) = target.and_then(|target| self.context_cell(target)) {
            self.open_context_cell(cell);
        }
    }
}
