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

    /// Open a page over the others; a page open already comes back to the top, the pages opened over it closed, so that
    /// no page stands in the trail twice.
    pub fn open(&mut self, address: PageAddress) {
        match self.over.iter().position(|visit| visit.address == address) {
            Some(at) => self.over.truncate(at + 1),
            None => self.over.push(PageVisit { address, cursor: None }),
        }
    }

    /// Close the page on top, never Arrange.
    pub fn close(&mut self) {
        self.over.pop();
    }

    /// Close every page over Arrange.
    pub fn close_all(&mut self) {
        self.over.clear();
    }
}
