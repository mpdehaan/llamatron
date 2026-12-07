// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a page must provide to be a settings page, including its own keys.

use crate::fields::field::Field;
use crate::fields::field_page::nodes::Node;
use crate::keybindings::Binding;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::screen::text::Text;

pub trait Form: Identity + 'static {
    fn edited_kind(&self) -> String {
        String::new()
    }

    fn form(&self, app: &App) -> Vec<Node>;

    /// The labels of every field the page can show above its tab box, shown or not, whose width the labels take so
    /// that a value stays in its place while fields come and go.
    fn every_label(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// Asks for a new name. If this returns None, the Name field handles ENTER itself.
    fn rename(&self, _app: &mut App) -> Option<()> {
        None
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>]
    where
        Self: Sized,
    {
        &[]
    }

    /// Whether ESC leaves one layer at a time inside the tab box: from a panel to its tree, from the tree to the row of
    /// tabs, and only from there off the page.
    fn escapes_by_layer(&self) -> bool {
        false
    }

    /// While a row is being moved, only the page's own keys work.
    fn is_carrying(&self) -> bool {
        false
    }

    fn take_cursor_step(&mut self) -> Option<Step> {
        None
    }

    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        None
    }

    fn sides(&self, _app: &App) -> Option<Sides> {
        None
    }

    fn open_other_side(&self, _app: &mut App) {}

    /// The page is on top again, the layer above it closed.
    fn returned_to(&self, _app: &mut App) {}
}

const SIDE_COUNT: usize = 2;

/// The two top-level tabs of a page whose sides are pages of their own, and which is open.
#[derive(Clone, Copy)]
pub struct Sides {
    pub names: [&'static str; SIDE_COUNT],
    pub open: usize,
}

pub struct FormKeyEntry<F: 'static> {
    pub binding: &'static Binding,
    pub when: fn(&F, &App, Option<&Field>) -> bool,
    pub action: fn(&mut F, &mut App, &FormKeyPress<'_>),
}

pub fn on_any_row<F>(_form: &F, _app: &App, _row: Option<&Field>) -> bool {
    true
}

#[derive(Clone, Copy)]
pub struct FormKeyPress<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub row: Option<&'a Field>,
}
