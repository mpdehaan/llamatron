// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page as its author writes it: the owner whose settings it shows, its layout, the lines under it, and its
//! own keys. The settings framework does the rest.

use llamatron_model::file::data::Data;

use crate::fields::built::{self, At, NameAsked};
use crate::fields::layout::Layout;
use crate::fields::name_list::Moving;
use crate::fields::owner::Owner;
use crate::pages::field_page::{Form, Node, OwnOffer};
use crate::ui::app::App;
use crate::ui::page::Identity;
use crate::ui::stepping::Step;
use crate::ui::text::Text;

/// What a settings page says of itself, besides what names and places it.
pub trait SettingsPage: Identity + Sized + 'static {
    /// The kind of owner whose settings the page shows.
    type Owner: Owner;

    /// The owner whose settings the page shows.
    fn owner(&self) -> Self::Owner;

    /// What the page shows, top to bottom.
    fn layout(&self, app: &App) -> Layout<Self::Owner>;

    /// The lines under the settings and buttons.
    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// The page's own keys besides its fields', each with the rows it is offered on and what it does there.
    fn own_keys(&self) -> &'static [OwnOffer<Self>] {
        &[]
    }

    /// What the page keeps of Move mode, where it has a list of names.
    fn moving(&self) -> Option<&Moving> {
        None
    }

    /// What the page keeps of Move mode, to change it as a row is picked up, carried and put down.
    fn moving_mut(&mut self) -> Option<&mut Moving> {
        None
    }
}

impl<P: SettingsPage> Form for P {
    fn form(&self, app: &App) -> Vec<Node> {
        let owner = self.owner();
        if !owner.exists(app.document.song()) {
            return Vec::new();
        }
        let at = At { app, owner: &owner };
        built::nodes(self.layout(app), &at)
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        SettingsPage::remarks(self, app, width)
    }

    /// A field of a tab that lays out its own fields stores its setting in the page's owner.
    fn store(&self, app: &mut App, setting: &str, value: Option<Data>) -> bool {
        self.owner().write(app, setting, value);
        true
    }

    fn rename(&self, app: &mut App) -> Option<()> {
        let owner = self.owner();
        let at = At { app, owner: &owner };
        let asked = NameAsked::of(&self.layout(app), &at)?;
        asked.ask(app);
        Some(())
    }

    fn offers(&self) -> &'static [OwnOffer<Self>] {
        self.own_keys()
    }

    fn carrying(&self) -> bool {
        self.moving().is_some_and(Moving::is_carrying)
    }

    fn cursor_follows(&mut self) -> Option<Step> {
        self.moving_mut().and_then(Moving::take_follows)
    }
}
