// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Help, a dialog on the glass with two tabs: Keyboard Navigation, the keys list of the page it was opened over, and
//! About, the program's version, addresses and license, as the model words them, on the tab the session shows.

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs::ABOUT;
use llamatron_model::pages::about::about_lines;
use llamatron_session::open_dialog::HELP_TABS;
use llamatron_strings::text::window::ActionTitle;

use crate::description::button_bar::UiBarButton;
use crate::description::details::UiTabLabel;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle};
use crate::subwindows::dialog_tab;
use crate::subwindows::keys_list::keys_list;
use crate::window::targets::UiTargetRange;
use crate::window::UiWindow;

/// Help's two lists, described as Help opens, so that the keys list stays the page's under it.
#[derive(Clone, Debug, PartialEq)]
pub struct UiHelpDialog {
    keys: UiListDescription,
    about: UiListDescription,
}

impl UiHelpDialog {
    /// Help's lists over the window as it is.
    pub fn of(window: &UiWindow) -> UiHelpDialog {
        let rows = about_lines().into_iter().map(|line| vec![line]).collect();
        let about = UiListDescription::of_rows(rows, UiTargetRange::HelpAbout.first());
        UiHelpDialog { keys: keys_list(window), about }
    }

    /// The dialog on the tab shown: its tabs, that one chosen, over that tab's list, the other tab's list drawn unseen
    /// under it, so that choosing a tab never changes the dialog's size (the user, 2026-12-12).
    pub fn subwindow(&self, shown: TabName) -> UiSubwindowDescription {
        let (list, unseen) = if shown == ABOUT {
            (self.about.clone(), self.keys.clone())
        } else {
            (self.keys.clone(), self.about.clone())
        };
        let tabs = HELP_TABS.iter().enumerate().map(|(at, name)| UiTabLabel {
            icon: name.icon(),
            name: Some(*name),
            ..dialog_tab(at, &name.label(), *name == shown)
        });
        let dialog = UiSubwindowDescription::dialog(
            ActionTitle::HELP,
            UiSubwindowStyle::Wide,
            UiPageDescription::List(list),
            Vec::new(),
        );
        dialog.with_tabs(tabs.collect(), vec![UiPageDescription::List(unseen)]).with_close_button(
            Some(UiBarButton {
                icon: Some(Icon::Cross),
                ..UiBarButton::of(Command::Back, Availability::Enabled)
            }),
        )
    }
}
