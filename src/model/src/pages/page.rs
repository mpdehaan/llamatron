// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one of the arrangement's objects, declared as data for every front end: what stands above its tabs, and
//! where its tabs come from, in order.

use llamatron_core::editing::described::SettingsTab;

/// A page: what stands above its tabs, and the sources of its tabs in order.
pub struct Page {
    head: PageHead,
    tabs: &'static [TabSource],
}

impl Page {
    pub const fn new(head: PageHead, tabs: &'static [TabSource]) -> Page {
        Page { head, tabs }
    }

    /// What stands above the page's tabs.
    pub fn head(&self) -> PageHead {
        self.head
    }

    /// Where the page's tabs come from, in order.
    pub fn tabs(&self) -> &'static [TabSource] {
        self.tabs
    }
}

/// What stands above a page's tabs: nothing, or the object's own name, typed in a field of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHead {
    Nothing,
    Name,
}

/// Where some of a page's tabs come from: the object's own tabs as its layout places them, or one tab placed on the
/// object's own settings.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn() -> Vec<SettingsTab>),
    One(fn() -> SettingsTab),
}
