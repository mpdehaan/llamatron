// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stack of open pages: the main screen at the bottom, never closed, and the pages and dialogs opened over it, the
//! top one taking the keys. The main screen is held apart from the pages over it, so that there is always a page on top.

use crate::ui::page::Page;

/// The main screen and the pages open over it, in the order opened.
pub struct PageStack {
    main: Box<dyn Page>,
    over: Vec<Box<dyn Page>>,
}

impl PageStack {
    /// A stack holding the main screen alone.
    pub fn new(main: Box<dyn Page>) -> PageStack {
        PageStack {
            main,
            over: Vec::new(),
        }
    }

    /// How many pages are open, the main screen among them.
    pub fn count(&self) -> usize {
        1 + self.over.len()
    }

    /// The page on top, the main screen where nothing is open over it.
    pub fn top(&self) -> &dyn Page {
        self.over.last().unwrap_or(&self.main).as_ref()
    }

    /// The page on top, to change.
    pub fn top_mut(&mut self) -> &mut dyn Page {
        match self.over.last_mut() {
            Some(page) => page.as_mut(),
            None => self.main.as_mut(),
        }
    }

    /// The page at a place from the bottom, the main screen at 0.
    pub fn get(&self, place: usize) -> Option<&dyn Page> {
        match place.checked_sub(1) {
            None => Some(self.main.as_ref()),
            Some(above) => self.over.get(above).map(|page| page.as_ref()),
        }
    }

    /// The page at a place from the bottom, to change.
    pub fn get_mut(&mut self, place: usize) -> Option<&mut dyn Page> {
        match place.checked_sub(1) {
            None => Some(self.main.as_mut()),
            Some(above) => match self.over.get_mut(above) {
                Some(page) => Some(page.as_mut()),
                None => None,
            },
        }
    }

    /// Open a page over the others.
    pub fn open(&mut self, page: Box<dyn Page>) {
        self.over.push(page);
    }

    /// Close the page on top, unless it is the main screen.
    pub fn close_top(&mut self) {
        self.over.pop();
    }

    /// Close every page from a place up, keeping the main screen whatever the place.
    pub fn close_from(&mut self, place: usize) {
        self.over.truncate(place.saturating_sub(1));
    }

    /// Every page, the main screen first.
    pub fn iter(&self) -> impl Iterator<Item = &dyn Page> {
        std::iter::once(&self.main)
            .chain(self.over.iter())
            .map(|page| page.as_ref())
    }

    /// Every page, the main screen first, to change.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn Page>> {
        std::iter::once(&mut self.main).chain(self.over.iter_mut())
    }

    /// The highest page that is not a dialog, with its place: the one whose lines the dialogs over it are laid on.
    pub fn under_dialogs(&self) -> (usize, &dyn Page) {
        match self.over.iter().rposition(|page| !page.is_dialog()) {
            Some(above) => (above + 1, self.over[above].as_ref()),
            None => (0, self.main.as_ref()),
        }
    }
}
