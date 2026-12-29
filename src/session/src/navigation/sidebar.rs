// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use std::collections::BTreeSet;

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::navigation::focus::Focus;
use crate::navigation::KeyRegion;

/// What the filter's box takes.
pub const FILTER_LIMIT: TextLimit = TextLimit::ONE_LINE;

/// What the sidebar's tags and rows are described from: whether it is open, its mode, the text of its filter and the
/// groups folded under their headings.
pub type SidebarShown = (bool, Option<SidebarMode>, String, BTreeSet<ListGroupKind>);

/// Whether the sidebar is open, its list beside its tags; its mode, none until one is chosen; the row its cursor is on,
/// none until it is put on one; the text its list is filtered by; and which of its tags the cursor of the tags is on,
/// where it stays while the keys are elsewhere; which of its foot's buttons the keys' cursor is on there, counted from
/// the first; the part of the sidebar the keys were last in, where Left from the page's left edge brings them back to;
/// and whether the arrows on its list show each row's page, as they do after a click in the sidebar until the keys leave
/// it; and the groups of its list folded under their headings.
pub struct SidebarState {
    pub is_open: bool,
    pub mode: Option<SidebarMode>,
    pub cursor: Option<Focus>,
    pub filter: String,
    pub mode_cursor: usize,
    pub foot_cursor: usize,
    pub region: KeyRegion,
    pub is_browsing: bool,
    folded: BTreeSet<ListGroupKind>,
}

/// The sidebar as the window opens: closed, no mode chosen yet, the keys coming back to its list.
impl Default for SidebarState {
    fn default() -> SidebarState {
        SidebarState {
            is_open: false,
            mode: None,
            cursor: None,
            filter: String::new(),
            mode_cursor: 0,
            foot_cursor: 0,
            region: KeyRegion::List,
            is_browsing: false,
            folded: BTreeSet::new(),
        }
    }
}

impl SidebarState {
    /// The sidebar as another set opens: open or closed and on the mode it was, no row chosen, its filter empty and every
    /// group unfolded.
    pub(super) fn start_over(&mut self) {
        let SidebarState { is_open, mode, .. } = *self;
        *self = SidebarState { is_open, mode, ..SidebarState::default() };
    }

    /// Show a mode's list, no row chosen, the tags' cursor on its tag.
    pub fn choose_mode(&mut self, mode: SidebarMode) {
        self.mode = Some(mode);
        self.cursor = None;
        let tag = SidebarMode::ALL.iter().position(|each| *each == mode);
        self.mode_cursor = tag.unwrap_or(self.mode_cursor);
    }

    /// Filter the list by a text typed or pasted into its box.
    pub fn type_filter(&mut self, text: &str) {
        self.filter = FILTER_LIMIT.fit(text);
    }

    /// What the sidebar's tags and rows are described from now.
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
