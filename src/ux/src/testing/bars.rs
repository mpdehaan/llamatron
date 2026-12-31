// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the tests' reader sees the keys' cursor in the window, and the buttons that it clicks by the titles they show.

use llamatron_model::commands::command::Command;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::text::window::ActionTitle;

use super::finding::expect_shown;
use super::UiDescriptionReader;
use crate::description::button_bar::UiBarButton;
use crate::description::subwindow::UiSubwindowDescription;
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{UiChosenAction, UiRegionClick, UiUserInput};

/// The region that the page sends before a button of a region that is clicked: the page gives the sidebar's foot and the
/// buttons under a page no region of their own, and the top bar none.
fn region_sent_first(region: KeyRegion) -> Option<KeyRegion> {
    match region {
        KeyRegion::TopBar => None,
        KeyRegion::Foot => Some(KeyRegion::List),
        KeyRegion::PageButtons => Some(KeyRegion::Page),
        KeyRegion::Filter | KeyRegion::List | KeyRegion::Page | KeyRegion::ContextBar => {
            Some(region)
        }
    }
}

impl UiDescriptionReader {
    /// The region of the window that shows the keys' cursor: a bar, a part of the sidebar, the page's buttons, or else
    /// the page.
    pub fn keys_region(&self) -> KeyRegion {
        let has_button_cursor = self.details().is_some_and(|page| page.button_cursor.is_some());
        let by_cursor = [
            (self.top_bar().is_some_and(|bar| bar.cursor.is_some()), KeyRegion::TopBar),
            (self.context_bar().is_some_and(|bar| bar.cursor.is_some()), KeyRegion::ContextBar),
            (has_button_cursor, KeyRegion::PageButtons),
        ];
        let on_bar = by_cursor.into_iter().find(|(has_cursor, _)| *has_cursor);
        let in_sidebar = self.sidebar().and_then(|sidebar| sidebar.keys_in);
        on_bar.map(|(_, region)| region).or(in_sidebar).unwrap_or(KeyRegion::Page)
    }

    /// Click where a region of the window has nothing, which gives it the keys.
    pub fn click_region(&mut self, region: KeyRegion) {
        self.send(UiUserInput::Region(UiRegionClick { region }));
    }

    /// The title of the button that the keys' cursor is on, of the top bar, the sidebar's foot or the page's own.
    pub fn button_under_cursor(&self) -> Option<&str> {
        let region = self.keys_region();
        let command = match region {
            KeyRegion::TopBar => self.top_bar()?.cursor,
            KeyRegion::Foot => self.sidebar()?.foot_cursor,
            KeyRegion::PageButtons => self.details()?.button_cursor,
            _ => None,
        };
        self.button(region, command?).map(|button| button.title.as_str())
    }

    /// The titles of a region's buttons, from the left.
    pub fn button_titles(&self, region: KeyRegion) -> Vec<String> {
        self.buttons(region).into_iter().map(|button| button.title.clone()).collect()
    }

    #[track_caller]
    pub fn titled_button(&self, region: KeyRegion, title: &str) -> &UiBarButton {
        let button = self.buttons(region).into_iter().find(|button| button.title == title);
        expect_shown(button, "button of the bar", title, || self.button_titles(region))
    }

    /// Click a region's button by the title it shows, as the page sends it; what the engine is asked for.
    #[track_caller]
    pub fn click_titled(&mut self, region: KeyRegion, title: &str) -> Vec<UiEngineRequest> {
        let action = self.titled_button(region, title).action;
        if let Some(region) = region_sent_first(region) {
            self.send(UiUserInput::ButtonRegion(UiRegionClick { region }));
        }
        self.choose_action(action)
    }

    /// Click a region's button twice by the title it shows: the page sends the first click as any, then the second as one
    /// of two.
    #[track_caller]
    pub fn double_click_titled(&mut self, region: KeyRegion, title: &str) {
        let action = self.titled_button(region, title).action;
        self.click_titled(region, title);
        self.send(UiUserInput::SecondClick(UiChosenAction { action }));
    }

    /// Click the square of the keys list, which the page sends with no region before it.
    #[track_caller]
    pub fn click_help_square(&mut self) {
        let titles = || self.legend_squares().iter().map(|square| square.title.clone()).collect();
        let square = self.legend_squares().iter().find(|square| square.title == ActionTitle::HELP);
        let square = expect_shown(square, "square of the context bar", ActionTitle::HELP, titles);
        let action = square.action;
        self.choose_action(action);
    }

    /// Click a button of the open dialog by the title it shows.
    #[track_caller]
    pub fn click_dialog_button(&mut self, title: &str) {
        let button = self.dialog_buttons().iter().find(|button| button.title == title);
        let button = expect_shown(button, "button of the dialog", title, || self.dialog_titles());
        self.choose_action(button.action);
    }

    /// Click the X in the corner of the open dialog.
    #[track_caller]
    pub fn click_dialog_x(&mut self) {
        let button = match self.subwindow() {
            Some(UiSubwindowDescription::Open { close_button, .. }) => close_button.as_ref(),
            _ => None,
        };
        let action = expect_shown(button, "X of a dialog", "", || self.dialog_titles()).action;
        self.choose_action(action);
    }

    /// Click the glass around the open dialog.
    #[track_caller]
    pub fn click_around_dialog(&mut self) {
        let closing = match self.subwindow() {
            Some(UiSubwindowDescription::Open { close, .. }) => *close,
            _ => None,
        };
        let titles = || self.dialog_titles();
        let action = expect_shown(closing, "dialog that a click around it closes", "", titles);
        self.choose_action(action);
    }

    fn choose_action(&mut self, action: Command) -> Vec<UiEngineRequest> {
        self.send(UiUserInput::Action(UiChosenAction { action }))
    }

    /// The titles of the open dialog's buttons, in order; none where no dialog is open.
    pub fn dialog_titles(&self) -> Vec<String> {
        self.dialog_buttons().iter().map(|button| button.title.clone()).collect()
    }

    /// The title of the open dialog's button that the keys' cursor is on.
    pub fn dialog_button_under_cursor(&self) -> Option<&str> {
        let UiSubwindowDescription::Open { button_cursor, .. } = self.subwindow()? else {
            return None;
        };
        let is_under_cursor = |button: &&UiBarButton| Some(button.action) == *button_cursor;
        let button = self.dialog_buttons().iter().find(is_under_cursor);
        button.map(|button| button.title.as_str())
    }

    fn dialog_buttons(&self) -> &[UiBarButton] {
        match self.subwindow() {
            Some(UiSubwindowDescription::Open { buttons, .. }) => buttons,
            _ => &[],
        }
    }
}
