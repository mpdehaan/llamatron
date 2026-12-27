// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs that a page is asked for, built as its sources add them: each tab is added by its name with what builds it,
//! so that a page asked for its tabs' names or for one tab builds no other.

use llamatron_core::editing::tab_name::TabName;

use crate::pages::page_tab::PageTab;

/// Which of a page's tabs are built: every one, the first, the one of a name, or none, where only their names are asked
/// for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WantedTabs {
    Every,
    First,
    Named(TabName),
    NamesAlone,
}

/// The names of the tabs added so far, in order, and those of the tabs that are wanted.
pub struct TabBuilder {
    wanted: WantedTabs,
    names: Vec<TabName>,
    tabs: Vec<PageTab>,
}

impl TabBuilder {
    pub fn new(wanted: WantedTabs) -> TabBuilder {
        TabBuilder { wanted, names: Vec::new(), tabs: Vec::new() }
    }

    /// Adds a tab after the others, built only where it is wanted.
    pub fn add(&mut self, name: TabName, build: impl FnOnce() -> PageTab) {
        let is_wanted = match self.wanted {
            WantedTabs::Every => true,
            WantedTabs::First => self.names.is_empty(),
            WantedTabs::Named(wanted) => wanted == name,
            WantedTabs::NamesAlone => false,
        };
        self.names.push(name);
        if is_wanted {
            self.tabs.push(PageTab { name, ..build() });
        }
    }

    /// Adds tabs that are built already.
    pub fn add_built(&mut self, tabs: Vec<PageTab>) {
        for tab in tabs {
            self.add(tab.name, || tab);
        }
    }

    /// Makes a change to each tab built by what adds some.
    pub(crate) fn change_added(
        &mut self,
        add: impl FnOnce(&mut TabBuilder),
        change: impl Fn(&mut PageTab),
    ) {
        let before = self.tabs.len();
        add(self);
        self.tabs[before..].iter_mut().for_each(change);
    }

    /// The names of the tabs added, in order.
    pub(crate) fn names(&self) -> &[TabName] {
        &self.names
    }

    /// The tab of a name to change it; none where it is not built.
    pub(crate) fn tab_mut(&mut self, name: TabName) -> Option<&mut PageTab> {
        self.tabs.iter_mut().find(|tab| tab.name == name)
    }

    /// The tabs built, in order.
    pub(crate) fn tabs_mut(&mut self) -> &mut [PageTab] {
        &mut self.tabs
    }

    /// The tabs built, in order.
    pub fn into_tabs(self) -> Vec<PageTab> {
        self.tabs
    }
}
