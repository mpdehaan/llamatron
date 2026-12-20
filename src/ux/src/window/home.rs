// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home: the cursor put on the first thing of the region the keys are in, the one closest to its upper left (3536 B).

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;

use crate::description::page::UiPageDescription;
use crate::window::UiWindow;

/// The first button of a bar, and the first of the sidebar's mode icons.
const FIRST: usize = 0;

impl UiWindow {
    /// Home where the keys are: on the page, a drawing's or a page of its own's first step where the cursor is in one,
    /// else the page's first place; in the sidebar's list its first row; on a bar its first button; on the mode icons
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
            KeyRegion::TopBar | KeyRegion::Foot | KeyRegion::PageButtons => {
                self.session.navigation.set_bar_cursor(region, FIRST);
            }
            KeyRegion::Modes => self.session.navigation.sidebar_mut().mode_cursor = FIRST,
            KeyRegion::Filter => {}
        }
    }

    /// Home on the page: the first step where the cursor is in a pattern's drawing or on a page of its own's steps,
    /// else the page's first place.
    fn go_home_on_page(&mut self) {
        if self.own_editor().is_some() {
            self.press_on_own_editor(Key::Home);
            return;
        }
        if self.press_on_pattern(Key::Home) {
            return;
        }
        if let Some(first) = home_place(&self.describe_page()) {
            self.session.navigation.trail_mut().top_mut().cursor = Some(first);
        }
    }
}

/// The page's place closest to its upper left that is not one of its tabs: Arrange's corner, a settings page's first
/// field, a list page's first row; none on a page with no such place.
fn home_place(page: &UiPageDescription) -> Option<Focus> {
    let is_home = |place: &Focus| !matches!(place, Focus::Tab(_)) && !place.is_drop_only();
    page.places().into_iter().map(|(_, place)| place).find(is_home)
}
