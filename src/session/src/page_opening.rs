// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening a page over the others: what opens it, which decides where the keys go and what goes on playing, and the page
//! shown.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::navigation::page_address::PageAddress;
use crate::navigation::KeyRegion;
use crate::set_session::SetSession;

/// What opens a page, which decides what goes with it: a link of the page shown; a key or a button, the keys going to
/// the page; a cell of the line over the page, which shows the page as a person left it, the keys going to it; a row of
/// the sidebar's list opened, the keys going to the page and a pattern's Listen going on with the pattern shown (3550 A);
/// or the sidebar's list browsed, Listen going on too, the keys staying on the list and the page replacing a row's page
/// shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageOpener {
    Link,
    Command,
    ContextCell,
    SidebarRow,
    Browsing,
}

impl PageOpener {
    /// Whether the keys go to the page opened.
    fn is_giving_keys(self) -> bool {
        matches!(self, PageOpener::Command | PageOpener::ContextCell | PageOpener::SidebarRow)
    }

    /// Whether a pattern's Listen playing goes on with the pattern shown.
    pub fn is_going_on_listening(self) -> bool {
        matches!(self, PageOpener::SidebarRow | PageOpener::Browsing)
    }
}

/// A page to open over the others: the tab it shows, none for its first, and what opens it.
#[derive(Clone)]
pub struct PageOpening {
    pub address: PageAddress,
    pub tab: Option<TabName>,
    pub by: PageOpener,
}

impl PageOpening {
    /// A page opened on its first tab.
    pub fn new(address: PageAddress, by: PageOpener) -> PageOpening {
        PageOpening { address, tab: None, by }
    }
}

impl SetSession {
    /// Open a page, where the set has what it shows, or it is the stress table, the pages open staying open; whether it
    /// opened.
    pub fn open_page(&mut self, opening: PageOpening) -> bool {
        let is_shown = opening.address == PageAddress::StressTable
            || opening.address.is_live(self.document.scope());
        if is_shown {
            self.show_opened(opening);
        }
        is_shown
    }

    /// The item that a list of the sidebar comes back to, by its name: the one last opened from it, where the list still
    /// has it, else its first; none where the list is empty.
    pub fn item_to_reopen(&self, mode: SidebarMode) -> Option<String> {
        let rows = mode.rows(self.document.scope());
        let last = self.navigation.sidebar().last_opened(mode).and_then(|name| rows.row(name));
        last.or_else(|| rows.first()).map(|row| row.name.clone())
    }

    /// Show a page opened, on its tab, in a window of settings where it is shown in one, or as a person left it from a
    /// cell of the line over the page, the keys going to it where what opens it gives them.
    fn show_opened(&mut self, opening: PageOpening) {
        let PageOpening { address, tab, by } = opening;
        if by == PageOpener::Browsing && self.navigation.trail().top().is_row_opened() {
            self.navigation.close_page();
        }
        if by == PageOpener::ContextCell {
            self.navigation.show_named_page(address);
        } else if self.window_title(&address).is_some() {
            self.navigation.open_in_window(address);
            if tab.is_some() {
                self.navigation.trail_mut().top_mut().show_tab(tab);
            }
        } else {
            self.navigation.open(address);
            self.navigation.trail_mut().top_mut().show_tab(tab);
        }
        if by.is_giving_keys() {
            self.navigation.give_keys(KeyRegion::Page);
        }
    }

    /// The title of the window of settings that a page is shown in; none for a page shown on the glass.
    fn window_title(&self, address: &PageAddress) -> Option<String> {
        Page::window_title(&address.page_object(self.document.scope())?)
    }

    /// The title of the window of settings that a page is open in; none where none is open.
    pub fn page_window_title(&self) -> Option<String> {
        self.window_title(&self.navigation.trail().in_window()?.address)
    }

    /// The window of a tab of what the page on the glass shows, by the tab's name; none where that page has no such
    /// window.
    pub fn tab_window(&self, tab: TabName) -> Option<PageAddress> {
        let over = Box::new(self.navigation.trail().on_glass().address.clone());
        let window = PageAddress::Window { over, tab };
        window.is_live(self.document.scope()).then_some(window)
    }
}
