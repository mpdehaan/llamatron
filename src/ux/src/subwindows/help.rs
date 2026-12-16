// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Help, a dialog on the glass with two tabs: Keyboard Navigation, the keys list of the page it was opened over, and
//! About, the program's version, addresses and license, as the model words them. F1 opens it on the keys, F3 on About; the arrows, PgUp and PgDn or a click
//! choose a tab, and ESC, the X in its upper right corner or a click outside it closes it.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs::{ABOUT, HELP_KEYS};
use llamatron_model::pages::about::about_lines;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use crate::description::button_bar::UiBarButton;
use crate::description::details::UiTabLabel;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::keys_list::keys_list;
use crate::subwindows::{dialog_tab, dialog_tab_at, stepped_tab};
use crate::window::targets::{UiTargetId, UiTargetRange};
use crate::window::UiWindow;

/// Help's tabs in their order.
const TABS: [TabName; 2] = [HELP_KEYS, ABOUT];

/// Help open: each tab's list, and the tab shown.
#[derive(Clone, Debug, PartialEq)]
pub struct UiHelpDialog {
    keys: UiListDescription,
    about: UiListDescription,
    shown: TabName,
}

impl UiHelpDialog {
    /// Help over the window as it is, on a tab.
    pub fn of(window: &UiWindow, shown: TabName) -> UiHelpDialog {
        let rows = about_lines().into_iter().map(|line| vec![line]).collect();
        let about = UiListDescription::of_rows(rows, UiTargetRange::HelpAbout.first());
        UiHelpDialog { keys: keys_list(window), about, shown }
    }

    /// The dialog: its tabs, the tab shown chosen, over that tab's list, the other tab's list drawn unseen under it, so
    /// that choosing a tab never changes the dialog's size (the user, 2026-12-12).
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let (list, unseen) = if self.shown == ABOUT {
            (self.about.clone(), self.keys.clone())
        } else {
            (self.keys.clone(), self.about.clone())
        };
        let tabs = TABS.iter().enumerate().map(|(at, name)| UiTabLabel {
            icon: name.icon(),
            name: Some(*name),
            ..dialog_tab(at, &name.label(), *name == self.shown)
        });
        let dialog = UiSubwindowDescription::dialog(
            ActionTitle::HELP,
            UiPageDescription::List(list),
            Vec::new(),
        );
        dialog
            .with_tabs(tabs.collect(), vec![UiPageDescription::List(unseen)])
            .with_close_button(Some(UiBarButton::of(Command::Back, Availability::Enabled)))
    }

    /// A key on Help: Left and PgUp show the tab before, Right and PgDn the tab after, stopping at either end; false
    /// for any other key.
    pub fn press(&mut self, key: Key) -> bool {
        let at = TABS.iter().position(|name| *name == self.shown).unwrap_or_default();
        let Some(stepped) = stepped_tab(key, at, TABS.len()) else { return false };
        if let Some(name) = TABS.get(stepped) {
            self.shown = *name;
        }
        true
    }

    /// Show the tab a target stands for; false where it stands for none.
    pub fn click(&mut self, target: UiTargetId) -> bool {
        let tab = dialog_tab_at(target).and_then(|at| TABS.get(at));
        if let Some(name) = tab {
            self.shown = *name;
        }
        tab.is_some()
    }
}
