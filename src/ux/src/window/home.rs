// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home: the cursor put on the first thing of the region the keys are in, its topmost, the leftmost of that row (3536 B,
//! 3643 A).

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;

use crate::description::details::UiFieldDescription;
use crate::description::page::UiPageDescription;
use crate::window::field_arrows::upper_left_field;
use crate::window::live_page::show;
use crate::window::UiWindow;

/// The first button of a bar, and the first of the sidebar's mode icons.
const FIRST: usize = 0;

impl UiWindow {
    /// Home where the keys are: on the page, a drawing's or a page of its own's first step where the cursor is in one,
    /// else the page's topmost place; in the sidebar's list its first row; on a bar its first button; on the mode icons
    /// the first; nothing in the filter box, which is its only place.
    pub(crate) fn go_home(&mut self) {
        let region = self.session.navigation.region();
        match region {
            KeyRegion::Page => self.go_home_on_page(),
            KeyRegion::List => {
                let rows = self.sidebar().list.places();
                if let Some((_, first)) = rows.into_iter().next() {
                    self.browse_sidebar(first);
                }
            }
            KeyRegion::TopBar
            | KeyRegion::ContextBar
            | KeyRegion::Foot
            | KeyRegion::PageButtons => {
                self.session.navigation.set_bar_cursor(region, FIRST);
            }
            KeyRegion::Modes => self.session.navigation.sidebar_mut().mode_cursor = FIRST,
            KeyRegion::Filter => {}
        }
    }

    /// Home on the page: the first step where the cursor is in a pattern's drawing or on a page of its own's steps,
    /// else the page's topmost place, a side or tab it goes to shown.
    fn go_home_on_page(&mut self) {
        if self.own_editor().is_some() {
            self.press_on_own_editor(Key::Home);
            return;
        }
        if self.press_on_pattern(Key::Home) {
            return;
        }
        let page = self.describe_page();
        let Some(first) = home_place(&page) else {
            return;
        };
        let visit = self.session.navigation.trail_mut().top_mut();
        if let (UiPageDescription::Details(details), Focus::Tab(name)) = (&*page, &first) {
            show(details, visit, *name);
        }
        visit.cursor = Some(first);
    }
}

/// The page's topmost place (3643 A): on a details page the first of the fields above its tabs, else its first tab, else
/// the leftmost field of its topmost row where a field is first; Arrange's corner; a list page's first row; none on a page with no such
/// place.
fn home_place(page: &UiPageDescription) -> Option<Focus> {
    let details = match page {
        UiPageDescription::Details(details) => Some(details),
        _ => None,
    };
    let above_tabs = details.into_iter().flat_map(|details| details.fields_above_tabs());
    if let Some(id) = above_tabs.filter_map(UiFieldDescription::id).next() {
        return Some(Focus::Field(id.clone()));
    }
    let labels = details.into_iter().flat_map(|details| &details.tabs.labels);
    if let Some(name) = labels.filter_map(|label| label.name).next() {
        return Some(Focus::Tab(name));
    }
    let first =
        page.places().into_iter().map(|(_, place)| place).find(|place| !place.is_drop_only())?;
    let upper_left = || details.and_then(|details| upper_left_field(details)).map(Focus::Field);
    match first {
        Focus::Field(_) => upper_left().or(Some(first)),
        _ => Some(first),
    }
}
