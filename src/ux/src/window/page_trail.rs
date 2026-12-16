// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages open, one over another, Arrange always first.

use llamatron_core::editing::tab_name::TabName;
use llamatron_session::pattern_page::PatternView;

use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_edit::{UiDragStart, UiTypedDigits};
use crate::window::input::UiGlassRoom;
use crate::window::page_address::UiPageAddress;

/// The kit's voice a page shows the settings of as it opens.
const FIRST_VOICE: usize = 1;

/// Arrange, and the pages open over it, each with where its cursor is, and the tab a pattern's page last showed, which
/// the next pattern's page opens on, so that patterns compare tab by tab. `ESC` closes the topmost, never Arrange.
pub struct UiPageTrail {
    arrange: UiPageVisit,
    over: Vec<UiPageVisit>,
    pattern_tab: Option<TabName>,
}

/// One page open, the cursor's place on it, none until the page first puts it somewhere, the name of the tab it
/// shows, none for its first, on a pattern's page the view it shows with its cursors and sections open and the step
/// that sounded as the window last described it, on a kit's Instrument side the voice whose settings it shows, by its
/// number from 1, and the digits being typed into a field or the drag along a gauge going on, where one is.
#[derive(Clone, PartialEq)]
pub struct UiPageVisit {
    pub address: UiPageAddress,
    pub cursor: Option<UiCursorPlace>,
    pub tab: Option<TabName>,
    pub pattern: PatternView,
    pub kit_voice: usize,
    pub sounding: Option<usize>,
    pub typed: Option<UiTypedDigits>,
    pub drag: Option<UiDragStart>,
    pub room: Option<UiGlassRoom>,
}

impl UiPageVisit {
    /// A page as it opens: on its first tab, its cursor not yet placed.
    pub fn of(address: UiPageAddress) -> UiPageVisit {
        UiPageVisit {
            address,
            cursor: None,
            tab: None,
            pattern: PatternView::default(),
            kit_voice: FIRST_VOICE,
            sounding: None,
            typed: None,
            drag: None,
            room: None,
        }
    }
}

impl UiPageTrail {
    /// Arrange alone.
    pub fn at_arrange() -> UiPageTrail {
        UiPageTrail {
            arrange: UiPageVisit::of(UiPageAddress::Arrange),
            over: Vec::new(),
            pattern_tab: None,
        }
    }

    /// Note the tab the page on top shows where it is a pattern's, before the page on top changes.
    fn note_pattern_tab(&mut self) {
        let top = self.top();
        if top.address.is_pattern() {
            self.pattern_tab = top.tab;
        }
    }

    /// The page on top.
    pub fn top(&self) -> &UiPageVisit {
        self.over.last().unwrap_or(&self.arrange)
    }

    /// The page on top, to move its cursor.
    pub fn top_mut(&mut self) -> &mut UiPageVisit {
        match self.over.last_mut() {
            Some(visit) => visit,
            None => &mut self.arrange,
        }
    }

    /// Open a page over the others, on its first tab, a pattern's on the tab a pattern's page last showed; a page open
    /// already comes back to the top, the pages opened over it closed, so that no page stands in the trail twice.
    pub fn open(&mut self, address: UiPageAddress) {
        self.note_pattern_tab();
        let tab = self.pattern_tab.filter(|_| address.is_pattern());
        match self.over.iter().position(|visit| visit.address == address) {
            Some(at) => self.over.truncate(at + 1),
            None => {
                let room = self.top().room;
                self.over.push(UiPageVisit { room, ..UiPageVisit::of(address) });
            }
        }
        self.top_mut().tab = tab;
    }

    /// The room the page's glass has for a drawing, as the page measured it, on every page open.
    pub fn set_room(&mut self, room: UiGlassRoom) {
        self.arrange.room = Some(room);
        for visit in &mut self.over {
            visit.room = Some(room);
        }
    }

    /// Close the page on top, never Arrange.
    pub fn close(&mut self) {
        self.note_pattern_tab();
        self.over.pop();
    }

    /// Close every page over Arrange.
    pub fn close_all(&mut self) {
        self.note_pattern_tab();
        self.over.clear();
    }

    /// Every page open over Arrange, from the bottom.
    pub fn pages_mut(&mut self) -> impl Iterator<Item = &mut UiPageVisit> {
        self.over.iter_mut()
    }

    /// Close a page over Arrange by its place from the bottom, with every page over it.
    pub fn close_from(&mut self, at: usize) {
        self.note_pattern_tab();
        self.over.truncate(at);
    }
}
