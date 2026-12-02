// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of tabs over a list page: which tab shows, the keys on the row, and the cursor's way onto it and off it. The
//! list under the row is a list page of its own, which shows the chosen tab's rows.

use llamatron_names::page_names;

use super::{CursorMark, ListKeyEntry, ListPage, Listing};
use crate::fields::tab_box::TAB_ROW_LINES;
use crate::keybindings::{KeyClass, ListPage as Keys, Shared as SharedBindings, TabBar as TabKeys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, Step};
use crate::page_core::app::App;
use crate::page_core::page::{Drawn, Identity, Keyed, Named, Page};
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::tab_bar::{boxed_tabs, inner_width, TabBar, TabName};

/// The blank lines inside a row of tabs' box above and below the list.
const INSIDE_ABOVE: usize = 1;
const INSIDE_BELOW: usize = 1;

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

/// A listing under a row of tabs, whose rows are the chosen tab's, which `chosen_tab` names.
pub trait TabbedListing: Listing {
    /// The tabs' labels, in order.
    fn tabs(&self, app: &App) -> Vec<String>;

    /// The keys the row of tabs offers besides moving along it and into the chosen tab.
    fn tab_key_entries(&self) -> &'static [ListKeyEntry<Self>]
    where
        Self: Sized;

    /// The label of the tab a row is in, which a search's ENTER chooses.
    fn tab_of(&self, app: &App, row: &str) -> String;
}

/// A list page under a row of tabs.
pub struct TabbedListPage<L: TabbedListing> {
    list: ListPage<L>,
    /// Whether the cursor is on the row of tabs.
    on_tabs: bool,
}

impl<L: TabbedListing> TabbedListPage<L> {
    pub fn new(listing: L) -> TabbedListPage<L> {
        TabbedListPage {
            list: ListPage::new(listing),
            on_tabs: false,
        }
    }

    /// The tab before or after the chosen one, stopping at both ends, the cursor on its first row.
    fn step_tab(&mut self, app: &mut App, step: Step) {
        let tabs = self.list.listing.tabs(app);
        let page = self.name();
        let chosen = chosen_tab(app, page, &tabs);
        let here = tabs.iter().position(|tab| *tab == chosen).unwrap_or(0);
        let place = stepped_place(here, tabs.len(), step);
        choose_tab(app, page, &tabs[place]);
        self.list.list.set_place(0);
    }

    /// From the row of tabs into the chosen tab, onto its first row.
    fn enter_tab(&mut self) {
        self.on_tabs = false;
        self.list.list.set_place(0);
    }

    /// The keys on the row of tabs: along it, into the chosen tab, the listing's own, and PgUp and PgDn.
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

    /// A key on the row of tabs: Down into the list, along the tabs, into the chosen tab, a search begun from it, or one
    /// of the listing's own; says whether the key was one.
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

    /// Down from the row of tabs onto the first row shown; Up there goes nowhere.
    fn leave_tabs_down(&mut self, app: &App, key: &str) {
        let matches = self.list.matches(app);
        if arrow_step(key) == Step::Forward && !matches.is_empty() {
            self.on_tabs = false;
            self.list.list.set_place(matches[0]);
        }
    }

    /// One of the listing's own keys on the row of tabs, where the chosen tab offers it.
    fn act_on_tabs(&mut self, app: &mut App, item: &KeyItem) {
        let entries = self.list.listing.tab_key_entries();
        let Some(entry) = entries.iter().find(|entry| item.is(entry.binding)) else {
            return;
        };
        if (entry.when)(&self.list.listing, app, None) {
            (entry.action)(&mut self.list.listing, app, None);
        }
    }

    /// A key under the row of tabs that the tabs answer: Tab up to them, PgUp and PgDn along them, and Up from the first
    /// row onto them; says whether the key was one.
    fn press_under_tabs(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if item.is(&SharedBindings::TO_TABS) {
            self.on_tabs = true;
        } else if item.is(&TabKeys::TAB_PAGES) {
            self.step_tab(app, item.step_of(key));
        } else if item.is(&Keys::SELECT)
            && self.list.on_first_row(app)
            && arrow_step(key) == Step::Back
        {
            self.on_tabs = true;
        } else {
            return false;
        }
        true
    }

    /// A search's start or its ENTER: the cursor stays on the row it was on, which a search finds among every tab's rows
    /// and ENTER finds again in its own tab, which it chooses.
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

    /// The list inside the tabs' box.
    fn body_lines(&self, app: &App, size: Size) -> Vec<Text> {
        let taken = TAB_ROW_LINES + INSIDE_ABOVE + INSIDE_BELOW + 1;
        let inside = Size {
            width: inner_width(size.width),
            height: size.height.saturating_sub(taken),
        };
        let mark = if self.on_tabs {
            CursorMark::Hidden
        } else {
            CursorMark::Shown
        };
        let mut lines = vec![Text::default(); INSIDE_ABOVE];
        lines.extend(self.list.table_lines(app, inside, mark));
        lines.extend(vec![Text::default(); INSIDE_BELOW]);
        let tabs = self.list.listing.tabs(app);
        let chosen = chosen_tab(app, self.name(), &tabs);
        let shown: Vec<TabName> = tabs.iter().map(|tab| TabName::plain(tab)).collect();
        let bar = TabBar {
            tabs: &shown,
            chosen: tabs.iter().position(|tab| *tab == chosen).unwrap_or(0),
            here: self.on_tabs,
        };
        boxed_tabs(bar, size.width, &lines)
    }
}

impl<L: TabbedListing> Named for TabbedListPage<L> {
    fn name(&self) -> &'static str {
        self.list.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.list.class()
    }
}

impl<L: TabbedListing> Keyed for TabbedListPage<L> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        self.list.lay_out(app, screen);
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

    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let place = if self.on_tabs {
            page_names::TABS.to_string()
        } else {
            self.list.cursor_place(app)
        };
        let mut map = Map::default();
        map.mark_place(&place);
        Drawn {
            lines: self.body_lines(app, Size { width, height }),
            map,
        }
    }

    fn identity(&self) -> &dyn Identity {
        self.list.identity()
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self.list.identity_mut()
    }
}
