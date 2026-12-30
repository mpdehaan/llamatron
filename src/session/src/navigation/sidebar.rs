// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_document::history::Renames;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::navigation::focus::Focus;
use crate::navigation::KeyRegion;

/// What the filter's box takes.
pub const FILTER_LIMIT: TextLimit = TextLimit::ONE_LINE;

/// What the sidebar's rows are described from: whether it is open, its mode, the text of its filter and the
/// groups folded under their headings.
pub type SidebarShown = (bool, Option<SidebarMode>, String, BTreeSet<ListGroupKind>);

/// Whether the sidebar is open, its list at the left of the page; its mode, none until one is chosen; the row its cursor
/// is on, none until it is put on one; the text its list is filtered by; which of its foot's buttons the keys' cursor is
/// on there, counted from the first; the part of the sidebar the keys were last in, where Left from the page's left edge
/// brings them back to; whether the arrows on its list show each row's page, as they do after a click in the sidebar
/// until the keys leave it; the groups of its list folded under their headings; and the item last opened from each
/// mode's list, by its name.
pub struct SidebarState {
    pub is_open: bool,
    pub mode: Option<SidebarMode>,
    pub cursor: Option<Focus>,
    pub filter: String,
    pub foot_cursor: usize,
    pub region: KeyRegion,
    pub is_browsing: bool,
    folded: BTreeSet<ListGroupKind>,
    last_opened: BTreeMap<SidebarMode, String>,
}

/// The sidebar as the window opens: closed, no mode chosen yet, the keys coming back to its list.
impl Default for SidebarState {
    fn default() -> SidebarState {
        SidebarState {
            is_open: false,
            mode: None,
            cursor: None,
            filter: String::new(),
            foot_cursor: 0,
            region: KeyRegion::List,
            is_browsing: false,
            folded: BTreeSet::new(),
            last_opened: BTreeMap::new(),
        }
    }
}

impl SidebarState {
    /// The sidebar as another set opens: open or closed and on the mode it was, no row chosen, its filter empty, every
    /// group unfolded and no item opened yet.
    pub(super) fn start_over(&mut self) {
        let SidebarState { is_open, mode, .. } = *self;
        *self = SidebarState { is_open, mode, ..SidebarState::default() };
    }

    /// Show a mode's list, no row chosen.
    pub fn choose_mode(&mut self, mode: SidebarMode) {
        self.mode = Some(mode);
        self.cursor = None;
    }

    pub(super) fn set_last_opened(&mut self, mode: SidebarMode, name: String) {
        self.last_opened.insert(mode, name);
    }

    pub(crate) fn last_opened(&self, mode: SidebarMode) -> Option<&str> {
        self.last_opened.get(&mode).map(String::as_str)
    }

    pub(super) fn follow_renames(&mut self, renames: &Renames) {
        for (mode, name) in &mut self.last_opened {
            if let Some(section) = mode.list().section {
                renames.follow(name, section);
            }
        }
    }

    /// Filter the list by a text typed or pasted into its box.
    pub fn type_filter(&mut self, text: &str) {
        self.filter = FILTER_LIMIT.fit(text);
    }

    /// What the sidebar's rows are described from now.
    pub fn shown(&self) -> SidebarShown {
        (self.is_open, self.mode, self.filter.clone(), self.folded.clone())
    }

    /// Whether a group of the list shows its rows under its heading: every group does until it is folded, and every
    /// group does while the filter has text, its rows that match showing; a folded group folds again once the filter is
    /// cleared (3379 A).
    pub fn is_open(&self, group: &ListGroupKind) -> bool {
        !self.filter.is_empty() || !self.folded.contains(group)
    }

    /// Fold a group of the list under its heading, or open it where it is folded.
    pub fn open_or_close(&mut self, group: ListGroupKind) {
        if !self.folded.remove(&group) {
            self.folded.insert(group);
        }
    }
}
