// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages open, one over another, Arrange always first.

use crate::window::cursor_place::CursorPlace;
use crate::window::page_address::PageAddress;

/// Arrange, and the pages open over it, each with where its cursor is. `ESC` closes the topmost, never Arrange.
pub struct PageTrail {
    arrange: PageVisit,
    over: Vec<PageVisit>,
}

/// One page open, and the cursor's place on it, none until the page first puts it somewhere.
pub struct PageVisit {
    pub address: PageAddress,
    pub cursor: Option<CursorPlace>,
}

impl PageTrail {
    /// Arrange alone.
    pub fn at_arrange() -> PageTrail {
        PageTrail {
            arrange: PageVisit { address: PageAddress::Arrange, cursor: None },
            over: Vec::new(),
        }
    }

    /// The page on top.
    pub fn top(&self) -> &PageVisit {
        self.over.last().unwrap_or(&self.arrange)
    }

    /// The page on top, to move its cursor.
    pub fn top_mut(&mut self) -> &mut PageVisit {
        match self.over.last_mut() {
            Some(visit) => visit,
            None => &mut self.arrange,
        }
    }

    /// Open a page over the others.
    pub fn open(&mut self, address: PageAddress) {
        self.over.push(PageVisit { address, cursor: None });
    }

    /// Close the page on top, never Arrange.
    pub fn close(&mut self) {
        self.over.pop();
    }

    /// The breadcrumbs of the pages open over Arrange, from the first opened to the top.
    pub fn breadcrumbs(&self) -> Vec<String> {
        self.over.iter().filter_map(|visit| visit.address.breadcrumb()).collect()
    }

    /// Close every page over Arrange.
    pub fn close_all(&mut self) {
        self.over.clear();
    }
}
