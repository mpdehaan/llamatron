// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stack of open layers: the main screen at the bottom, never closed, and the pages and dialogs opened over it, the
//! top one taking the keys. The main screen is held apart from the layers over it, so that there is always a page under
//! every dialog.

use crate::ui::app::App;
use crate::ui::page::{Dialog, Keyed, Layer, Page};

/// The main screen and the layers open over it, in the order opened.
pub struct PageStack {
    main: Box<dyn Page>,
    over: Vec<Layer>,
}

impl PageStack {
    pub fn new(main: Box<dyn Page>) -> PageStack {
        PageStack {
            main,
            over: Vec::new(),
        }
    }

    pub fn count(&self) -> usize {
        1 + self.over.len()
    }

    /// The layer on top, which takes the keys.
    pub fn top(&self) -> &dyn Keyed {
        match self.over.last() {
            Some(layer) => layer.keyed(),
            None => self.main.as_ref(),
        }
    }

    pub fn top_mut(&mut self) -> &mut dyn Keyed {
        match self.over.last_mut() {
            Some(layer) => layer.keyed_mut(),
            None => self.main.as_mut(),
        }
    }

    /// Whether the layer on top is a dialog.
    pub fn top_is_dialog(&self) -> bool {
        self.over.last().is_some_and(Layer::is_dialog)
    }

    /// The dialog on top, where the layer on top is one.
    pub fn top_dialog(&self) -> Option<&dyn Dialog> {
        self.over.last().and_then(Layer::dialog)
    }

    /// The page at a place of the stack, counted from the main screen, where a page stands there.
    pub fn page_at(&self, place: usize) -> Option<&dyn Page> {
        match place.checked_sub(1) {
            None => Some(self.main.as_ref()),
            Some(above) => self.over.get(above).and_then(Layer::page),
        }
    }

    pub fn page_at_mut(&mut self, place: usize) -> Option<&mut Box<dyn Page>> {
        match place.checked_sub(1) {
            None => Some(&mut self.main),
            Some(above) => self.over.get_mut(above).and_then(Layer::page_mut),
        }
    }

    /// The name of each layer, the main screen first, as a walk of the program tells one place from another: a page's name
    /// in a stack, a dialog's own.
    pub fn stack_names(&self) -> Vec<String> {
        let mut names = vec![self.main.stack_name().to_string()];
        for layer in &self.over {
            let name = match layer {
                Layer::Page(page) => page.stack_name(),
                Layer::Dialog(dialog) => dialog.name(),
            };
            names.push(name.to_string());
        }
        names
    }

    /// The place of the lowest page whose thing is no longer in the set, which an undo or redo can take away.
    pub fn first_gone(&self, app: &App) -> Option<usize> {
        (0..self.count()).find(|place| {
            self.page_at(*place)
                .is_some_and(|page| !page.still_exists(app))
        })
    }

    pub fn open(&mut self, layer: Layer) {
        self.over.push(layer);
    }

    pub fn close_top(&mut self) {
        self.over.pop();
    }

    pub fn close_from(&mut self, place: usize) {
        self.over.truncate(place.saturating_sub(1));
    }

    /// Every page of the stack, from the main screen up, the dialogs between them passed over.
    pub fn pages(&self) -> impl Iterator<Item = &dyn Page> {
        std::iter::once(self.main.as_ref()).chain(self.over.iter().filter_map(Layer::page))
    }

    /// Every page of the stack, to change, such as to follow a rename.
    pub fn pages_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn Page>> {
        std::iter::once(&mut self.main).chain(self.over.iter_mut().filter_map(Layer::page_mut))
    }

    /// The dialogs over the page under them, from the lowest up.
    pub fn dialogs_over(&self, under: usize) -> impl Iterator<Item = &dyn Dialog> {
        self.over.iter().skip(under).filter_map(Layer::dialog)
    }

    /// The page under the dialogs on top, and its place in the stack.
    pub fn under_dialogs(&self) -> (usize, &dyn Page) {
        match self.over.iter().rposition(|layer| !layer.is_dialog()) {
            Some(above) => match &self.over[above] {
                Layer::Page(page) => (above + 1, page.as_ref()),
                Layer::Dialog(_) => (0, self.main.as_ref()),
            },
            None => (0, self.main.as_ref()),
        }
    }
}
