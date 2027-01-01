// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The navigation state: the pages open with the cursor on each, where the person is in the sidebar, the region the
//! keys go to, and the cursors of the bars of buttons, everything named by identity.

pub(crate) mod arranged_places;
pub mod focus;
pub mod gesture;
pub mod grid;
pub mod open_pages;
pub mod page_address;
pub mod page_context;
pub mod sidebar;

use llamatron_document::history::Renames;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::navigation::open_pages::OpenPages;
use crate::navigation::page_address::PageAddress;
use crate::navigation::page_context::PageContext;
use crate::navigation::sidebar::SidebarState;
use crate::pattern_page::roll_behind::RollChoices;

/// The regions that take the keys: the sidebar's, its filter box, its list and the buttons at its foot; the page; the
/// top bar's buttons; the page's own buttons under its tab box, such as Copy; and the context bar under the top bar,
/// with the llama, the cells of the page's things and the squares of Help and of the legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum KeyRegion {
    Filter,
    List,
    Page,
    TopBar,
    ContextBar,
    Foot,
    PageButtons,
}

impl KeyRegion {
    /// Whether the region is part of the sidebar.
    pub fn is_in_sidebar(self) -> bool {
        matches!(self, KeyRegion::Filter | KeyRegion::List | KeyRegion::Foot)
    }

    /// Whether the keys in the region copy and delete the item the page shows: on the page and on its own buttons.
    pub fn edits_page_item(self) -> bool {
        matches!(self, KeyRegion::Page | KeyRegion::PageButtons)
    }

    /// Whether the keys in the region copy and delete the item of the sidebar's list's row under its cursor: on the
    /// list and on the buttons at its foot.
    pub fn edits_list_item(self) -> bool {
        matches!(self, KeyRegion::List | KeyRegion::Foot)
    }
}

/// Where the person is: the pages open, the sidebar, the region the keys go to, which of the top bar's buttons, of the
/// context bar's and of the page's own buttons the keys' cursor is on there, each counted from the left of those shown,
/// and what the person chose to see behind the notes of the patterns' piano rolls.
pub struct Navigation {
    open_pages: OpenPages,
    sidebar: SidebarState,
    region: KeyRegion,
    top_bar_cursor: usize,
    context_bar_cursor: usize,
    page_button_cursor: usize,
    roll_choices: RollChoices,
}

/// Arrange alone, the sidebar closed, the keys on the page, every bar's cursor on its first button.
impl Default for Navigation {
    fn default() -> Navigation {
        Navigation {
            open_pages: OpenPages::default(),
            sidebar: SidebarState::default(),
            region: KeyRegion::Page,
            top_bar_cursor: 0,
            context_bar_cursor: 0,
            page_button_cursor: 0,
            roll_choices: RollChoices::default(),
        }
    }
}

impl Navigation {
    /// The pages open.
    pub fn trail(&self) -> &OpenPages {
        &self.open_pages
    }

    /// The pages open, to open, close or move on.
    pub fn trail_mut(&mut self) -> &mut OpenPages {
        &mut self.open_pages
    }

    /// What the person chose to see behind the notes of the patterns' piano rolls.
    pub(crate) fn roll_choices(&self) -> &RollChoices {
        &self.roll_choices
    }

    /// The same choices, to change.
    pub(crate) fn roll_choices_mut(&mut self) -> &mut RollChoices {
        &mut self.roll_choices
    }

    /// Where the person is in the sidebar.
    pub fn sidebar(&self) -> &SidebarState {
        &self.sidebar
    }

    /// Where the person is in the sidebar, to move.
    pub fn sidebar_mut(&mut self) -> &mut SidebarState {
        &mut self.sidebar
    }

    /// The region the keys go to.
    pub fn region(&self) -> KeyRegion {
        self.region
    }

    /// Give the keys to a region; a region of the sidebar is where Left from the page's left edge brings them back to,
    /// and keys leaving the sidebar end its browsing.
    pub fn give_keys(&mut self, region: KeyRegion) {
        if region.is_in_sidebar() {
            self.sidebar.region = region;
        } else {
            self.sidebar.is_browsing = false;
        }
        self.region = region;
    }

    /// A click in the sidebar gives it the keys, and the arrows on its list then show each row's page until the keys
    /// leave the sidebar (the user, 2026-12-14).
    pub fn click_sidebar(&mut self, region: KeyRegion) {
        self.give_keys(region);
        self.sidebar.is_browsing = true;
    }

    /// Where Left from the page's left edge takes the keys: the part of the open sidebar they last left it from; nowhere
    /// while it is closed.
    pub fn sidebar_return(&self) -> Option<KeyRegion> {
        self.sidebar.is_open.then_some(self.sidebar.region)
    }

    /// The mode whose list the sidebar has open; none while it is closed.
    pub fn open_mode(&self) -> Option<SidebarMode> {
        self.sidebar.mode.filter(|_| self.sidebar.is_open)
    }

    /// Open the sidebar on a mode's list, the keys going to it.
    pub fn open_sidebar(&mut self, mode: SidebarMode) {
        self.sidebar.choose_mode(mode);
        self.sidebar.is_open = true;
        self.give_keys(KeyRegion::List);
    }

    /// Close the sidebar, the keys going back to the page where they were in it.
    pub(crate) fn close_sidebar(&mut self) {
        self.sidebar.is_open = false;
        if self.region.is_in_sidebar() {
            self.give_keys(KeyRegion::Page);
        }
    }

    /// Where the keys' cursor is along a bar of buttons, the top bar's, the context bar's, the sidebar's foot's or
    /// the page's own, counted from its left.
    pub fn bar_cursor(&self, region: KeyRegion) -> usize {
        match region {
            KeyRegion::Foot => self.sidebar.foot_cursor,
            KeyRegion::PageButtons => self.page_button_cursor,
            KeyRegion::ContextBar => self.context_bar_cursor,
            _ => self.top_bar_cursor,
        }
    }

    /// Put the keys' cursor on a button of a bar, counted from its left.
    pub fn set_bar_cursor(&mut self, region: KeyRegion, at: usize) {
        match region {
            KeyRegion::Foot => self.sidebar.foot_cursor = at,
            KeyRegion::PageButtons => self.page_button_cursor = at,
            KeyRegion::ContextBar => self.context_bar_cursor = at,
            _ => self.top_bar_cursor = at,
        }
    }

    /// Open a page on its first tab, over the others or in place of where it was among them. A row of the sidebar's list
    /// opened with the keys in the sidebar belongs to nothing but itself; any other page belongs to what the page shown
    /// does, and on Arrange to the clip its cursor is on: that clip's track is the one a pattern is heard through, and its
    /// scale the one a played key is written in.
    pub fn open(&mut self, address: PageAddress) {
        let shown = self.open_pages.on_glass();
        let of_shown = || {
            let on_arrange = shown.cursor_clip().filter(|_| shown.address == PageAddress::Arrange);
            let context = on_arrange.map_or_else(|| shown.context.clone(), PageContext::Clip);
            context.of_page_opened(&address)
        };
        let of_row = PageContext::from_row(&address).filter(|_| self.region.is_in_sidebar());
        let context = of_row.unwrap_or_else(of_shown);
        self.open_in_context(address, context);
    }

    /// Open the page of an item chosen in a list of the set's items, which belongs to nothing but itself.
    pub(crate) fn open_listed(&mut self, address: PageAddress) {
        let context = PageContext::from_row(&address).unwrap_or_default();
        self.open_in_context(address, context);
    }

    fn open_in_context(&mut self, address: PageAddress, context: PageContext) {
        self.open_pages.show(address, context);
        if let Some((mode, name)) = self.open_pages.on_glass().opened_row() {
            self.sidebar.set_last_opened(mode, name.to_string());
        }
        self.open_pages.top_mut().show_tab(None);
    }

    /// Show a page that a cell of the context bar names, as a person left it where it is open, the cells staying
    /// as they are.
    pub(crate) fn show_named_page(&mut self, address: PageAddress) {
        let context = self.open_pages.on_glass().context.clone();
        self.open_pages.show(address, context);
    }

    /// Open a page in a window of settings over the page shown, on its first tab.
    pub(crate) fn open_in_window(&mut self, address: PageAddress) {
        self.open_pages.show_in_window(address);
    }

    /// Every page open on what it showed under its new name, every pattern a person chose something for, and the item last
    /// opened from each list of the sidebar, where a change of the set renamed it.
    pub fn follow_renames(&mut self, renames: &Renames) {
        self.roll_choices.follow_renames(renames);
        self.sidebar.follow_renames(renames);
        self.open_pages.pages_mut().for_each(|visit| {
            visit.address.follow_renames(renames);
            visit.context.follow_renames(renames);
        });
    }

    /// The button let go: the rows of the piano roll it went down on follow the pattern's notes again, whichever page is
    /// on top now.
    pub fn free_roll_rows(&mut self) {
        self.open_pages.pages_mut().for_each(|visit| visit.pattern.free_rows());
    }

    /// Close the pages a change of the set took away (`OpenPages::close_gone`).
    pub(crate) fn close_gone(&mut self, are_gone: &[bool]) {
        self.open_pages.close_gone(are_gone);
    }

    /// Close the page on top, never Arrange, the keys given back to the page where they were on its buttons or on the
    /// context bar.
    pub fn close_page(&mut self) {
        self.open_pages.close();
        self.leave_page_bars();
    }

    /// Show the page at a place among those open, Arrange at the first (`ARRANGE_PLACE`), every page over it closed, the
    /// keys given back to the page where they were on its buttons or on the context bar.
    pub fn show_page(&mut self, at: usize) {
        self.open_pages.close_from(at);
        self.leave_page_bars();
    }

    /// Arrange alone, no row of the sidebar's list chosen, nothing chosen for any piano roll and the keys on the page, as
    /// a set opens; whether the sidebar is open, its mode and the bars' cursors stay as they were.
    pub fn start_over(&mut self) {
        self.roll_choices = RollChoices::default();
        self.open_pages.start_over();
        self.sidebar.start_over();
        self.give_keys(KeyRegion::Page);
    }

    /// The keys given back to the page where they were on the buttons of a page just closed, or on the context bar.
    fn leave_page_bars(&mut self) {
        if matches!(self.region, KeyRegion::PageButtons | KeyRegion::ContextBar) {
            self.give_keys(KeyRegion::Page);
        }
    }
}
