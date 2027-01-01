// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page open in a window of settings over the page on the glass, as the window describes it, and what is read of the
//! page under it.

use llamatron_core::editing::tab_name::TabName;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;

use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::pages::describe_other_choices;
use crate::window::UiWindow;

impl UiWindow {
    /// What is read or done as if no page were open in a window of settings, the page on the glass then the one shown.
    pub(super) fn on_glass<T>(&mut self, read: impl FnOnce(&mut UiWindow) -> T) -> T {
        let Some(visit) = self.session.navigation.trail_mut().replace_window(None) else {
            return read(self);
        };
        let context = self.described_context.take();
        let done = read(self);
        self.described_context = context;
        self.session.navigation.trail_mut().replace_window(Some(visit));
        done
    }

    /// Whether a page is open in a window of settings, over the page on the glass.
    pub(crate) fn has_page_window(&self) -> bool {
        self.session.navigation.trail().in_window().is_some()
    }

    /// The window of settings that a page is open in: the page under the window's title, the looks of its other tabs, and
    /// of its tab under the other choices of its columns, giving the window the size of the largest; none where no page is
    /// open in one.
    pub(super) fn page_window(&self) -> Option<UiSubwindowDescription> {
        let title = self.session.page_window_title()?;
        let (page, cursor) = self.described_page();
        let mut look = UiPageDescription::clone(&page);
        look.set_cursor(cursor.target);
        let tabs = self.other_tabs(&look).into_iter().map(|tab| self.page_on_tab(tab));
        let others = tabs.chain(self.page_under_other_choices()).collect();
        Some(UiSubwindowDescription::settings_window(&title, look).with_tabs(Vec::new(), others))
    }

    /// The page shown as it is under each other choice of its tab's columns, with no cursor.
    fn page_under_other_choices(&self) -> impl Iterator<Item = UiPageDescription> {
        let choices = describe_other_choices(&self.session.document, &self.shown_visit());
        choices.into_iter().map(|choice| {
            let mut page = UiPageDescription::Details(Box::new(choice));
            page.set_cursor(None);
            page
        })
    }

    /// The tabs of a page that it does not show.
    fn other_tabs(&self, page: &UiPageDescription) -> Vec<TabName> {
        let UiPageDescription::Details(details) = page else { return Vec::new() };
        let others = details.tabs.labels.iter().filter(|tab| !tab.is_chosen);
        others.filter_map(|tab| tab.name).collect()
    }

    /// The page shown as it is on another of its tabs, with no cursor.
    fn page_on_tab(&self, tab: TabName) -> UiPageDescription {
        let mut shown = self.shown_visit();
        shown.visit.show_tab(Some(tab));
        let mut page = self.build_page(&shown);
        page.set_cursor(None);
        page
    }

    /// Open a page that is shown in a window of settings, such as Global, over the page, in place of any window of
    /// settings open; close it where it is the one open.
    pub(super) fn open_or_close_page_window(&mut self, address: PageAddress) {
        let was_open = *self.page_address() == address;
        self.leave_settings_window();
        if !was_open {
            self.open_with_keys(address);
        }
    }

    /// Open the window of a tab of what the page on the glass shows, by the tab's name, or close it where it is open;
    /// nothing where that page has no such window.
    pub(super) fn open_or_close_tab_window(&mut self, tab: TabName) {
        if let Some(address) = self.session.tab_window(tab) {
            self.open_or_close_page_window(address);
        }
    }

    /// Open a window of settings of the session's own, any other closed first; or close it, where it is open.
    pub(super) fn open_or_close_settings_window(
        &mut self,
        is_open: bool,
        open: impl FnOnce(&mut SetSession),
    ) {
        self.leave_settings_window();
        if !is_open {
            open(&mut self.session);
        }
    }

    /// Close the window of settings open, where one is.
    fn leave_settings_window(&mut self) {
        if self.session.has_settings_window() {
            self.leave_dialog();
        }
    }
}
