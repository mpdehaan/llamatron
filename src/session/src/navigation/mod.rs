// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The navigation state: the pages open with the cursor on each, where the person is in the sidebar, the region the
//! keys go to, and the cursors of the bars of buttons, everything named by identity.

pub mod focus;
pub mod gesture;
pub mod grid;
pub mod page_address;
pub mod sidebar;
pub mod trail;

use llamatron_document::history::Renames;
use llamatron_model::commands::command::Command;

use crate::navigation::page_address::PageAddress;
use crate::navigation::sidebar::SidebarState;
use crate::navigation::trail::PageTrail;
use crate::pattern_page::roll_behind::RollChoices;

/// The regions that take the keys, the sidebar's from its top: its mode icons, its filter box, its list and the buttons at its foot; then the page; the top bar's buttons; and the page's own
/// buttons under its tab box, such as Listen and Stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum KeyRegion {
    Modes,
    Filter,
    List,
    Page,
    TopBar,
    Foot,
    PageButtons,
}

impl KeyRegion {
    /// Whether the region is part of the sidebar.
    pub fn is_in_sidebar(self) -> bool {
        !matches!(self, KeyRegion::Page | KeyRegion::TopBar | KeyRegion::PageButtons)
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

/// Where the person is: the pages open, the sidebar, the region the keys go to, which of the top bar's buttons and of
/// the page's own buttons the keys' cursor is on there, each counted from the left of those shown, the top bar's
/// buttons the window is too narrow to show, which the cursor skips (3414 A), and what the person chose to see behind the
/// notes of the patterns' piano rolls.
pub struct Navigation {
    trail: PageTrail,
    sidebar: SidebarState,
    region: KeyRegion,
    top_bar_cursor: usize,
    page_button_cursor: usize,
    hidden_top_bar_buttons: Vec<Command>,
    roll_choices: RollChoices,
}

/// Arrange alone, the sidebar with no mode chosen, the keys on the page, every bar's cursor on its first button, every
/// top-bar button shown.
impl Default for Navigation {
    fn default() -> Navigation {
        Navigation {
            trail: PageTrail::default(),
            sidebar: SidebarState::default(),
            region: KeyRegion::Page,
            top_bar_cursor: 0,
            page_button_cursor: 0,
            hidden_top_bar_buttons: Vec::new(),
            roll_choices: RollChoices::default(),
        }
    }
}

impl Navigation {
    /// The pages open.
    pub fn trail(&self) -> &PageTrail {
        &self.trail
    }

    /// The pages open, to open, close or move on.
    pub fn trail_mut(&mut self) -> &mut PageTrail {
        &mut self.trail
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

    /// Where Left from the page's left edge takes the keys: the sidebar's region they last left it from, but never the
    /// mode keys, which stand in the top bar and are reached only by Up (the user, 2026-12-14); there, its list.
    pub fn sidebar_return(&self) -> KeyRegion {
        match self.sidebar.region {
            KeyRegion::Modes => KeyRegion::List,
            region => region,
        }
    }

    /// Where the keys' cursor is along a bar of buttons, the top bar's, the sidebar's foot's or the page's own, counted
    /// from its left.
    pub fn bar_cursor(&self, region: KeyRegion) -> usize {
        match region {
            KeyRegion::Foot => self.sidebar.foot_cursor,
            KeyRegion::PageButtons => self.page_button_cursor,
            _ => self.top_bar_cursor,
        }
    }

    /// Put the keys' cursor on a button of a bar, counted from its left.
    pub fn set_bar_cursor(&mut self, region: KeyRegion, at: usize) {
        match region {
            KeyRegion::Foot => self.sidebar.foot_cursor = at,
            KeyRegion::PageButtons => self.page_button_cursor = at,
            _ => self.top_bar_cursor = at,
        }
    }

    /// Whether the top bar shows the button of an action, the window wide enough for it.
    pub fn is_on_top_bar(&self, action: Command) -> bool {
        !self.hidden_top_bar_buttons.contains(&action)
    }

    /// The top bar's buttons the window is too narrow to show, as the page measured them.
    pub fn hide_top_bar_buttons(&mut self, actions: Vec<Command>) {
        self.hidden_top_bar_buttons = actions;
    }

    /// Open a page over the others, as the trail opens it; a pattern's page opened with the keys on a clip, on its page
    /// or its cell on Arrange, notes that clip, whose track the pattern is heard through (the user: a pattern opened
    /// through a track plays through that track's instrument) and whose scale a played key is written in, while one
    /// opened from the sidebar notes none.
    pub fn open(&mut self, address: PageAddress) {
        let is_through_clip = address.is_pattern() && self.region == KeyRegion::Page;
        let opened_clip = self.trail.top().cursor_clip().filter(|_| is_through_clip);
        self.trail.open(address);
        self.trail.top_mut().opened_clip = opened_clip;
    }

    /// Whether a page is open over Arrange.
    pub fn is_open(&self, address: &PageAddress) -> bool {
        self.trail.pages().any(|visit| visit.address == *address)
    }

    /// Every page open on what it showed under its new name, and every pattern a person chose something for, where a
    /// change of the set renamed it.
    pub fn follow_renames(&mut self, renames: &Renames) {
        self.roll_choices.follow_renames(renames);
        self.trail.pages_mut().for_each(|visit| visit.address.follow_renames(renames));
    }

    /// The button let go: the rows of the piano roll it went down on follow the pattern's notes again, whichever page is
    /// on top now.
    pub fn free_roll_rows(&mut self) {
        self.trail.pages_mut().for_each(|visit| visit.pattern.free_rows());
    }

    /// Close the pages a change of the set took away (`PageTrail::close_gone`).
    pub(crate) fn close_gone(&mut self, at: usize) {
        self.trail.close_gone(at);
    }

    /// Close the page on top, never Arrange, the keys given back to the page where they were on its buttons.
    pub fn close_page(&mut self) {
        self.trail.close();
        self.leave_page_buttons();
    }

    /// Show the page at a place of the trail's pages, Arrange at the first (`ARRANGE_PLACE`), every page over it
    /// closed, the keys given back to the page where they were on its buttons.
    pub fn show_page(&mut self, at: usize) {
        self.trail.close_from(at);
        self.leave_page_buttons();
    }

    /// Arrange alone, the sidebar with no mode chosen, nothing chosen for any piano roll and the keys on the page, as a
    /// set opens; the bars' cursors stay where they were.
    pub fn start_over(&mut self) {
        self.roll_choices = RollChoices::default();
        self.trail.start_over();
        self.sidebar = SidebarState::default();
        self.give_keys(KeyRegion::Page);
    }

    /// The keys given back to the page where they were on the buttons of a page just closed.
    fn leave_page_buttons(&mut self) {
        if self.region == KeyRegion::PageButtons {
            self.give_keys(KeyRegion::Page);
        }
    }
}
