// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list page's row of tabs: which tab shows, the keys on the row, and the cursor's way onto it and off it.

use super::{ListPage, Listing};
use crate::keybindings::{ListPage as Keys, Shared as SharedBindings, TabBar as TabKeys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, Step};
use crate::page_core::app::App;

/// The label of a page's chosen tab: the one the session holds for the page, or the first.
pub fn chosen_tab(app: &App, page: &str, tabs: &[String]) -> String {
    let held = app.session.chosen_tabs.get(page);
    let chosen = tabs.iter().find(|tab| Some(*tab) == held);
    chosen.or(tabs.first()).cloned().unwrap_or_default()
}

/// Choose a page's tab by its label, for the session.
pub fn choose_tab(app: &mut App, page: &str, label: &str) {
    app.session
        .chosen_tabs
        .insert(page.to_string(), label.to_string());
}

impl<L: Listing> ListPage<L> {
    /// Whether the page has a row of tabs.
    pub(super) fn has_tabs(&self, app: &App) -> bool {
        !self.listing.tabs(app).is_empty()
    }

    /// The tab before or after the chosen one, stopping at both ends, the cursor on its first row.
    fn step_tab(&mut self, app: &mut App, step: Step) {
        let tabs = self.listing.tabs(app);
        let page = self.listing.name();
        let chosen = chosen_tab(app, page, &tabs);
        let here = tabs.iter().position(|tab| *tab == chosen).unwrap_or(0);
        let place = stepped_place(here, tabs.len(), step);
        choose_tab(app, page, &tabs[place]);
        self.list.set_place(0);
    }

    /// From the row of tabs into the chosen tab, onto its first row.
    fn enter_tab(&mut self) {
        self.on_tabs = false;
        self.list.set_place(0);
    }

    /// The keys on the row of tabs: along it, into the chosen tab, the listing's own, and PgUp and PgDn.
    pub(super) fn tab_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![
            self.bind(&TabKeys::ALONG_TABS),
            self.bind(&SharedBindings::INTO_TAB),
        ];
        for entry in self.listing.tab_key_entries() {
            if (entry.when)(&self.listing, app, None) {
                keys.push(self.bind(entry.binding));
            }
        }
        keys.push(self.bind(&TabKeys::TAB_PAGES));
        keys
    }

    /// A key on the row of tabs: Down into the list, along the tabs, into the chosen tab, a search begun from it, or one
    /// of the listing's own; says whether the key was one.
    pub(super) fn press_on_tabs(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if item.is(&TabKeys::ALONG_TABS) || item.is(&TabKeys::TAB_PAGES) {
            self.step_tab(app, item.step_of(key));
        } else if item.is(&SharedBindings::INTO_TAB) {
            self.enter_tab();
        } else if item.is(&Keys::SELECT) {
            self.leave_tabs_down(app, key);
        } else if item.is(&Keys::SEARCH) {
            self.on_tabs = false;
            return false;
        } else if !item.is(&Keys::BACK) {
            self.act_on_tabs(app, item);
        } else {
            return false;
        }
        true
    }

    /// Down from the row of tabs onto the first row shown; Up there goes nowhere.
    fn leave_tabs_down(&mut self, app: &App, key: &str) {
        let matches = self.matches(app);
        if arrow_step(key) == Step::Forward && !matches.is_empty() {
            self.on_tabs = false;
            self.list.set_place(matches[0]);
        }
    }

    /// One of the listing's own keys on the row of tabs, where the chosen tab offers it.
    fn act_on_tabs(&mut self, app: &mut App, item: &KeyItem) {
        let entries = self.listing.tab_key_entries();
        let Some(entry) = entries.iter().find(|entry| item.is(entry.binding)) else {
            return;
        };
        if (entry.when)(&self.listing, app, None) {
            (entry.action)(&mut self.listing, app, None);
        }
    }

    /// A key under the row of tabs that the tabs answer: Tab up to them, PgUp and PgDn along them, and Up from the first
    /// row onto them; says whether the key was one.
    pub(super) fn press_under_tabs(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if item.is(&SharedBindings::TO_TABS) {
            self.on_tabs = true;
        } else if item.is(&TabKeys::TAB_PAGES) {
            self.step_tab(app, item.step_of(key));
        } else if item.is(&Keys::SELECT) && self.on_first_row(app) && arrow_step(key) == Step::Back
        {
            self.on_tabs = true;
        } else {
            return false;
        }
        true
    }
}
