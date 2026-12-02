// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page the Rust tracker has not ported yet: it shows its name and takes no keys, so that the screen tour, following the
//! Python's pages past it, goes on to the pages after it, counting its stops apart from real differences.

use crate::keybindings::{KeyClass, Page as PageKeys};
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;
use crate::page_core::page::{Drawn, Identity, Keyed, Named, Page};
use crate::screen::text::Text;

pub struct NotPorted {
    /// The name of the page it stands for, as the frozen screens' tour records it.
    pub name: String,
}

/// The name the screen tour records for a page not ported yet.
pub const NOT_PORTED: &str = "(not ported)";

impl Named for NotPorted {
    fn name(&self) -> &'static str {
        NOT_PORTED
    }

    fn class(&self) -> &'static KeyClass {
        &PageKeys::CLASS
    }
}

impl Keyed for NotPorted {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        Vec::new()
    }

    fn press(&mut self, _app: &mut App, _item: &KeyItem, _key: &str) {}
}

impl Identity for NotPorted {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![self.name.clone()]
    }
}

impl Page for NotPorted {
    /// The name of the page it stands for, alone.
    fn drawn(&self, _app: &App, _width: usize, _height: usize) -> Drawn {
        Drawn::unmapped(vec![Text::plain(&self.name)])
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}
