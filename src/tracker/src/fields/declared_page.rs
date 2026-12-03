// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Turns a page's description of its settings into a working settings page.

use crate::fields::field_builder::{self, RenameAction, TargetContext};
use crate::fields::field_page::{Form, FormKeyEntry, Node, Sides};
use crate::fields::layout::PageLayout;
use crate::fields::name_list::MoveModeState;
use crate::fields::settings_target::SettingsTarget;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::screen::text::Text;

pub trait SettingsPage: Identity + Sized + 'static {
    type Target: SettingsTarget;

    fn target(&self) -> Self::Target;

    fn layout(&self, app: &App) -> PageLayout<Self::Target>;

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    fn own_keys(&self) -> &'static [FormKeyEntry<Self>] {
        &[]
    }

    fn sides(&self, _app: &App) -> Option<Sides> {
        None
    }

    fn open_other_side(&self, _app: &mut App) {}

    fn moving(&self) -> Option<&MoveModeState> {
        None
    }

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
        let context = TargetContext {
            app,
            target: &target,
        };
        field_builder::build_nodes(self.layout(app), &context)
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        SettingsPage::remarks(self, app, width)
    }

    fn rename(&self, app: &mut App) -> Option<()> {
        let target = self.target();
        let context = TargetContext {
            app,
            target: &target,
        };
        let rename_action = RenameAction::of(self.layout(app), &context)?;
        rename_action.ask(app);
        Some(())
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        self.own_keys()
    }

    fn sides(&self, app: &App) -> Option<Sides> {
        SettingsPage::sides(self, app)
    }

    fn open_other_side(&self, app: &mut App) {
        SettingsPage::open_other_side(self, app);
    }

    fn is_carrying(&self) -> bool {
        self.moving().is_some_and(MoveModeState::is_carrying)
    }

    fn take_cursor_step(&mut self) -> Option<Step> {
        self.moving_mut().and_then(MoveModeState::take_cursor_step)
    }
}
