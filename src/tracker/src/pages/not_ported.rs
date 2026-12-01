// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page the Rust tracker has not ported yet: it shows its name and takes no keys, so that the screen tour, following the
//! Python's pages past it, goes on to the pages after it, counting its stops apart from real differences.

use crate::keybindings::Page as PageKeys;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::{Keyed, Page};
use crate::ui::text::Text;

pub struct NotPorted {
    /// The page's name, as the frozen screens' tour records it.
    pub name: String,
}

/// The name the screen tour records for a page not ported yet.
pub const NOT_PORTED: &str = "(not ported)";

impl Keyed for NotPorted {
    fn name(&self) -> &'static str {
        NOT_PORTED
    }

    fn class(&self) -> &'static crate::keybindings::KeyClass {
        &PageKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        Vec::new()
    }

    fn press(&mut self, _app: &mut App, _item: &KeyItem, _key: &str) {}
}

impl Page for NotPorted {
    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        vec![Text::plain(&self.name)]
    }

    fn stack_name(&self) -> &str {
        &self.name
    }

    fn is_ported(&self) -> bool {
        false
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![self.name.clone()]
    }
}
