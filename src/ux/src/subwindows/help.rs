// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Help, a dialog on the glass with two tabs: Keyboard Navigation, the keys list of the page it was opened over, and
//! About, the program's version, addresses and license, as the model words them. F1 opens it on the keys, F3 on About; the arrows, PgUp and PgDn or a click
//! choose a tab, and ESC or the X in its corner closes it.

use llamatron_model::pages::about::about_lines;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_HELP_ABOUT, MSG_WINDOW_HELP_KEYS};

use crate::description::details::{UiTabId, UiTabLabel};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::keys_list::keys_list;
use crate::window::targets::{UiTargetId, UiTargetRange};
use crate::window::UiWindow;

/// Help's tabs in their order, each with its title.
const TABS: [(UiTabId, &str); 2] =
    [(UiTabId::KeyboardNavigation, MSG_WINDOW_HELP_KEYS), (UiTabId::About, MSG_WINDOW_HELP_ABOUT)];

/// Help open: each tab's list, and the tab shown.
#[derive(Clone, Debug, PartialEq)]
pub struct UiHelpDialog {
    keys: UiListDescription,
    about: UiListDescription,
    shown: UiTabId,
}

impl UiHelpDialog {
    /// Help over the window as it is, on a tab.
    pub fn of(window: &UiWindow, shown: UiTabId) -> UiHelpDialog {
        let rows = about_lines().into_iter().map(|line| vec![line]).collect();
        let about = UiListDescription::of_rows(rows, UiTargetRange::HelpAbout.first());
        UiHelpDialog { keys: keys_list(window), about, shown }
    }

    /// The dialog: its tabs, the tab shown chosen, over that tab's list, the other tab's list drawn unseen under it, so
    /// that choosing a tab never changes the dialog's size (the user, 2026-12-12).
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let (list, unseen) = match self.shown {
            UiTabId::About => (self.about.clone(), self.keys.clone()),
            _ => (self.keys.clone(), self.about.clone()),
        };
        let tabs =
            TABS.iter().zip(UiTargetRange::HelpTabs.first()..).map(|((id, title), target)| {
                UiTabLabel {
                    target: UiTargetId(target),
                    id: *id,
                    title: (*title).to_string(),
                    is_chosen: *id == self.shown,
                    is_group_start: false,
                    is_on: None,
                    name: None,
                }
            });
        let dialog = UiSubwindowDescription::dialog(
            ActionTitle::HELP,
            UiPageDescription::List(list),
            Vec::new(),
        );
        dialog.with_tabs(tabs.collect(), vec![UiPageDescription::List(unseen)])
    }

    /// A key on Help: Left and PgUp show the tab before, Right and PgDn the tab after, stopping at either end; false
    /// for any other key.
    pub fn press(&mut self, key: Key) -> bool {
        let by = match key {
            Key::Left | Key::PageUp => -1,
            Key::Right | Key::PageDown => 1,
            _ => return false,
        };
        let at = TABS.iter().position(|(id, _)| *id == self.shown).unwrap_or_default();
        if let Some((id, _)) = at.checked_add_signed(by).and_then(|at| TABS.get(at)) {
            self.shown = *id;
        }
        true
    }

    /// Show the tab a target stands for; false where it stands for none.
    pub fn click(&mut self, target: UiTargetId) -> bool {
        let at = target
            .0
            .checked_sub(UiTargetRange::HelpTabs.first())
            .and_then(|at| usize::try_from(at).ok());
        let tab = at.and_then(|at| TABS.get(at));
        if let Some((id, _)) = tab {
            self.shown = *id;
        }
        tab.is_some()
    }
}
