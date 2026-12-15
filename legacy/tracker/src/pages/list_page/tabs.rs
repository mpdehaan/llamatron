// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list page with tabs above its list. Its search covers every tab.

use llamatron_session::drawing::geometry::Size;
use llamatron_session::drawing::map::{Map, PageImage};

use super::{longest_legend, CursorMark, ListKeyEntry, ListPage, ListPageContent};
use crate::constants::pages;
use crate::fields::tab_box::TAB_ROW_LINES;
use crate::keybindings::{KeyClass, ListPage as Keys, Shared as SharedBindings, TabBar as TabKeys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, StepWay};
use crate::page_core::page::{legend_lines, HasKeyClass, Identity, Keyed, Page};
use crate::prelude::*;
use crate::widgets::panels::tab_bar::{boxed_tabs, inner_width, TabBar, TabName};

const INSIDE_ABOVE: usize = 1;
const INSIDE_BELOW: usize = 1;

pub(crate) fn chosen_tab(app: &App, page: &str, tabs: &[String]) -> String {
    let held = app.view.chosen_tabs.get(page);
    let chosen = tabs.iter().find(|tab| Some(*tab) == held);
    chosen.or(tabs.first()).cloned().unwrap_or_default()
}

pub(crate) fn choose_tab(app: &mut App, page: &str, label: &str) {
    app.view.chosen_tabs.insert(page.to_string(), label.to_string());
}

pub(crate) trait TabbedListing: ListPageContent {
    fn tabs(&self, app: &App) -> Vec<String>;

    fn tab_key_entries(&self) -> &'static [ListKeyEntry<Self>]
    where
        Self: Sized;

    fn tab_of(&self, app: &App, row: &str) -> String;
}

pub(crate) struct TabbedListPage<L: TabbedListing> {
    list: ListPage<L>,
    on_tabs: bool,
}

impl<L: TabbedListing> TabbedListPage<L> {
    pub(crate) fn new(listing: L) -> TabbedListPage<L> {
        TabbedListPage { list: ListPage::new(listing), on_tabs: false }
    }

    fn step_tab(&mut self, app: &mut App, step: StepWay) {
        let tabs = self.list.listing.tabs(app);
        let page = self.name();
        let chosen = chosen_tab(app, page, &tabs);
        let here = tabs.iter().position(|tab| *tab == chosen).unwrap_or(0);
        let place = stepped_place(here, tabs.len(), step);
        choose_tab(app, page, &tabs[place]);
        self.list.list.set_row(0);
    }

    fn enter_tab(&mut self) {
        self.on_tabs = false;
        self.list.list.set_row(0);
    }

    fn tab_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.list.bind(&Keys::BACK)];
        keys.extend(self.list.list.keys(self.class()));
        keys.push(self.list.bind(&TabKeys::ALONG_TABS));
        keys.push(self.list.bind(&SharedBindings::INTO_TAB));
        for entry in self.list.listing.tab_key_entries() {
            if (entry.when)(&self.list.listing, app, None) {
                keys.push(self.list.bind(entry.binding));
            }
        }
        keys.push(self.list.bind(&TabKeys::TAB_PAGES));
        keys
    }

    /// Returns whether the key was handled.
    fn press_on_tabs(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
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

    fn leave_tabs_down(&mut self, app: &App, key: &str) {
        let matches = self.list.matches(app);
        if arrow_step(key) == StepWay::Forward && !matches.is_empty() {
            self.on_tabs = false;
            self.list.list.set_row(matches[0]);
        }
    }

    fn act_on_tabs(&mut self, app: &mut App, item: &KeyItem) {
        let entries = self.list.listing.tab_key_entries();
        let Some(entry) = entries.iter().find(|entry| item.is(entry.binding)) else {
            return;
        };
        if (entry.when)(&self.list.listing, app, None) {
            (entry.action)(&mut self.list.listing, app, None);
        }
    }

    /// Returns whether the key was handled.
    fn press_under_tabs(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if item.is(&SharedBindings::TO_TABS) {
            self.on_tabs = true;
        } else if item.is(&TabKeys::TAB_PAGES) {
            self.step_tab(app, item.step_of(key));
        } else if item.is(&Keys::SELECT)
            && self.list.on_first_row(app)
            && arrow_step(key) == StepWay::Back
        {
            self.on_tabs = true;
        } else {
            return false;
        }
        true
    }

    fn follow_search(&mut self, app: &mut App, item: &KeyItem, before: Option<String>) {
        let Some(row) = before else {
            return;
        };
        if item.is(&Keys::SEARCH_KEEP) {
            let tab = self.list.listing.tab_of(app, &row);
            choose_tab(app, self.name(), &tab);
        } else if !item.is(&Keys::SEARCH) {
            return;
        }
        self.list.put_cursor_on(app, &row);
    }

    fn body_lines(&self, app: &App, size: Size) -> Vec<Text> {
        let taken = TAB_ROW_LINES + INSIDE_ABOVE + INSIDE_BELOW + 1;
        let inside =
            Size { width: inner_width(size.width), height: size.height.saturating_sub(taken) };
        let mark = if self.on_tabs { CursorMark::Hidden } else { CursorMark::Shown };
        let mut lines = vec![Text::default(); INSIDE_ABOVE];
        lines.extend(self.list.table_lines(app, inside, mark));
        lines.extend(vec![Text::default(); INSIDE_BELOW]);
        let tabs = self.list.listing.tabs(app);
        let chosen = chosen_tab(app, self.name(), &tabs);
        let shown: Vec<TabName> = tabs.iter().map(|tab| TabName::plain(tab)).collect();
        let bar = TabBar {
            tabs: &shown,
            chosen: tabs.iter().position(|tab| *tab == chosen).unwrap_or(0),
            has_cursor: self.on_tabs,
        };
        boxed_tabs(bar, size.width, &lines)
    }
}

impl<L: TabbedListing> HasKeyClass for TabbedListPage<L> {
    fn name(&self) -> &'static str {
        self.list.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.list.class()
    }
}

impl<L: TabbedListing> Keyed for TabbedListPage<L> {
    /// The legend keeps the most lines it took on every tab opened at this width, since a tab's rows can be read only
    /// while it is open.
    fn lay_out(&mut self, app: &App, screen: Size) {
        let counted = self.list.legend_counted;
        let count = self.list.clamp_cursor(app, screen.width);
        if counted == Some(count) {
            return;
        }
        let same_width = counted.is_some_and(|counted| counted.width == count.width);
        let before = if same_width { self.list.legend_lines } else { 0 };
        let on_tabs = self.on_tabs;
        self.on_tabs = true;
        let on_tab_row = legend_lines(&*self, app, screen.width);
        self.on_tabs = false;
        let in_list = longest_legend(self, |page| &mut page.list, app, count);
        self.on_tabs = on_tabs;
        self.list.legend_lines = before.max(on_tab_row).max(in_list);
        self.list.legend_counted = Some(count);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.on_tabs {
            return self.tab_row_keys(app);
        }
        let mut keys = self.list.keys(app);
        keys.push(self.list.bind(&SharedBindings::TO_TABS));
        keys.push(self.list.bind(&TabKeys::TAB_PAGES));
        keys
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        self.list.key_table_of(app, self.keys(app))
    }

    fn takes_text(&self) -> bool {
        self.list.takes_text()
    }

    fn type_text(&mut self, app: &mut App, character: char) {
        self.list.type_text(app, character);
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if self.on_tabs && self.press_on_tabs(app, item, key) {
            return;
        }
        if !self.list.takes_text() && self.press_under_tabs(app, item, key) {
            return;
        }
        let before = self.list.current(app);
        self.list.press(app, item, key);
        self.follow_search(app, item, before);
    }
}

impl<L: TabbedListing> Page for TabbedListPage<L> {
    fn go_to_row(&mut self, app: &App, row: &str) {
        self.on_tabs = false;
        self.list.go_to_row(app, row);
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage {
        let place =
            if self.on_tabs { pages::TABS.to_string() } else { self.list.cursor_place(app) };
        let mut map = Map::default();
        map.mark_place(&place);
        PageImage { lines: self.body_lines(app, Size { width, height }), map }
    }

    fn identity(&self) -> &dyn Identity {
        self.list.identity()
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self.list.identity_mut()
    }

    fn reserved_legend_lines(&self) -> usize {
        self.list.reserved_legend_lines()
    }
}
