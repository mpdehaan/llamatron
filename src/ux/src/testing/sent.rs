// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window sent to its page after the last input: the regions sent whole, and the cursors sent alone.

use crate::description::window::UiWindowDescription;

/// A region of the window sent whole, or its cursor sent without the rest of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSentPart {
    TopBar,
    Sidebar,
    SidebarCursor,
    ContextBar,
    Page,
    PageCursor,
    Legend,
    Subwindow,
    Status,
}

#[derive(Clone, Debug)]
pub struct UiLastSent {
    pub revision: u64,
    pub parts: Vec<UiSentPart>,
}

impl UiLastSent {
    pub fn new(described: &UiWindowDescription) -> UiLastSent {
        let parts = [
            (described.top_bar.is_some(), UiSentPart::TopBar),
            (described.sidebar.is_some(), UiSentPart::Sidebar),
            (described.sidebar_cursor.is_some(), UiSentPart::SidebarCursor),
            (described.context_bar.is_some(), UiSentPart::ContextBar),
            (described.page.is_some(), UiSentPart::Page),
            (described.page_cursor.is_some(), UiSentPart::PageCursor),
            (described.legend.is_some(), UiSentPart::Legend),
            (described.subwindow.is_some(), UiSentPart::Subwindow),
            (described.status.is_some(), UiSentPart::Status),
        ];
        let sent = parts.into_iter().filter(|(is_sent, _)| *is_sent);
        UiLastSent { revision: described.revision, parts: sent.map(|(_, part)| part).collect() }
    }

    pub fn has(&self, part: UiSentPart) -> bool {
        self.parts.contains(&part)
    }
}
