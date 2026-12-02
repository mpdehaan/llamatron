// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page as its author writes it: the target whose settings it shows, its layout, the lines under it, and its
//! own keys. The settings framework does the rest.

use crate::fields::field_builder::{self, RenameAction, TargetContext};
use crate::fields::field_page::{Form, FormKeyEntry, Node};
use crate::fields::layout::PageLayout;
use crate::fields::name_list::MoveModeState;
use crate::fields::settings_target::SettingsTarget;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::screen::text::Text;

/// What a settings page says of itself, besides what names and places it.
pub trait SettingsPage: Identity + Sized + 'static {
    /// The kind of target whose settings the page shows.
    type Target: SettingsTarget;

    /// The target whose settings the page shows.
    fn target(&self) -> Self::Target;

    /// What the page shows, top to bottom.
    fn layout(&self, app: &App) -> PageLayout<Self::Target>;

    /// The lines under the settings and buttons.
    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// The page's own keys besides its fields', each with the rows it is offered on and what it does there.
    fn own_keys(&self) -> &'static [FormKeyEntry<Self>] {
        &[]
    }

    /// What the page keeps of Move mode, where it has a list of names.
    fn moving(&self) -> Option<&MoveModeState> {
        None
    }

    /// What the page keeps of Move mode, to change it as a row is picked up, carried and put down.
    fn moving_mut(&mut self) -> Option<&mut MoveModeState> {
        None
    }
}

impl<P: SettingsPage> Form for P {
    fn form(&self, app: &App) -> Vec<Node> {
        let target = self.target();
        if !target.exists(&app.document) {
            return Vec::new();
        }
        let at = TargetContext {
            app,
            target: &target,
        };
        field_builder::build_nodes(self.layout(app), &at)
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        SettingsPage::remarks(self, app, width)
    }

    fn rename(&self, app: &mut App) -> Option<()> {
        let target = self.target();
        let at = TargetContext {
            app,
            target: &target,
        };
        let asked = RenameAction::of(self.layout(app), &at)?;
        asked.ask(app);
        Some(())
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        self.own_keys()
    }

    fn carrying(&self) -> bool {
        self.moving().is_some_and(MoveModeState::is_carrying)
    }

    fn cursor_follows(&mut self) -> Option<Step> {
        self.moving_mut().and_then(MoveModeState::take_follows)
    }
}
