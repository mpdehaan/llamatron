// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The open pages and dialogs. The main screen is always at the bottom, so there is a page under
//! every dialog.

use llamatron_session::drawing::geometry::Size;

use crate::page_core::page::{Dialog, Keyed, Layer, Page};
use crate::prelude::*;

pub(crate) struct PageStack {
    main: Box<dyn Page>,
    layers: Vec<Layer>,
}

impl PageStack {
    pub(crate) fn new(main: Box<dyn Page>) -> PageStack {
        PageStack { main, layers: Vec::new() }
    }

    pub(crate) fn count(&self) -> usize {
        1 + self.layers.len()
    }

    pub(crate) fn top(&self) -> &dyn Keyed {
        match self.layers.last() {
            Some(layer) => layer.keyed(),
            None => self.main.as_ref(),
        }
    }

    pub(crate) fn top_mut(&mut self) -> &mut dyn Keyed {
        match self.layers.last_mut() {
            Some(layer) => layer.keyed_mut(),
            None => self.main.as_mut(),
        }
    }

    pub(crate) fn top_is_dialog(&self) -> bool {
        self.layers.last().is_some_and(Layer::is_dialog)
    }

    pub(crate) fn top_dialog(&self) -> Option<&dyn Dialog> {
        self.layers.last().and_then(Layer::dialog)
    }

    pub(crate) fn page_at(&self, place: usize) -> Option<&dyn Page> {
        match place.checked_sub(1) {
            None => Some(self.main.as_ref()),
            Some(index) => self.layers.get(index).and_then(Layer::page),
        }
    }

    pub(crate) fn page_at_mut(&mut self, place: usize) -> Option<&mut Box<dyn Page>> {
        match place.checked_sub(1) {
            None => Some(&mut self.main),
            Some(index) => self.layers.get_mut(index).and_then(Layer::page_mut),
        }
    }

    pub(crate) fn first_missing(&self, app: &App) -> Option<usize> {
        (0..self.count()).find(|place| {
            self.page_at(*place).is_some_and(|page| !page.identity().still_exists(app))
        })
    }

    pub(crate) fn open(&mut self, layer: Layer) {
        self.layers.push(layer);
    }

    pub(crate) fn close_top(&mut self) {
        self.layers.pop();
    }

    pub(crate) fn close_from(&mut self, place: usize) {
        self.layers.truncate(place.saturating_sub(1));
    }

    pub(crate) fn pages_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn Page>> {
        std::iter::once(&mut self.main).chain(self.layers.iter_mut().filter_map(Layer::page_mut))
    }

    pub(crate) fn dialogs_over(&self, page_place: usize) -> impl Iterator<Item = &dyn Dialog> {
        self.layers.iter().skip(page_place).filter_map(Layer::dialog)
    }

    pub(crate) fn lay_out(&mut self, app: &App, screen: Size) {
        let (page_place, _) = self.under_dialogs();
        match page_place.checked_sub(1) {
            None => self.main.lay_out(app, screen),
            Some(place) => self.layers[place].keyed_mut().lay_out(app, screen),
        }
        for layer in self.layers.iter_mut().skip(page_place) {
            layer.keyed_mut().lay_out(app, screen);
        }
    }

    pub(crate) fn under_dialogs(&self) -> (usize, &dyn Page) {
        for (index, layer) in self.layers.iter().enumerate().rev() {
            if let Some(page) = layer.page() {
                return (index + 1, page);
            }
        }
        (0, self.main.as_ref())
    }
}
