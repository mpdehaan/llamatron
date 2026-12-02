// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a page of settings says of itself, which the settings page then draws and moves its cursor over: its form,
//! what its edits do, and its own keys, each with the rows it is offered on and what it does there.

use llamatron_model::file::data::Data;

use crate::fields::field::Field;
use crate::fields::field_page::nodes::Node;
use crate::keybindings::Binding;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::Identity;
use crate::ui::stepping::Step;
use crate::ui::text::Text;

/// What a page of settings says of itself, besides what names and places it: its form, and what its edits do.
pub trait Form: Identity + 'static {
    /// The kind of thing the page edits, where one page edits several kinds, as the plugin editor does each kind of
    /// generator, so that a walk of the program tells their fields apart; nothing where the page edits one kind.
    fn edited_kind(&self) -> String {
        String::new()
    }

    fn form(&self, app: &App) -> Vec<Node>;

    /// The lines under the settings and buttons.
    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// Write a setting that a field names, where the page keeps the settings it edits in one place, None taking it out
    /// of the file; false where the page keeps none so.
    fn store(&self, _app: &mut App, _setting: &str, _value: Option<Data>) -> bool {
        false
    }

    /// Ask for a new name for what the page shows, as ENTER on its Name field and F2 do; None where the page's Name is
    /// renamed some other way, which then reaches apply as ENTER on the Name field.
    fn rename(&self, _app: &mut App) -> Option<()> {
        None
    }

    /// The page's own keys besides its fields', each with the rows it is offered on and what it does there; a key that
    /// asks something leaves the edit that asks it in the app's asking, which the field under the cursor then asks.
    fn offers(&self) -> &'static [OwnOffer<Self>]
    where
        Self: Sized,
    {
        &[]
    }

    /// Whether the page is carrying one of its rows in Move mode, when only its own keys work.
    fn carrying(&self) -> bool {
        false
    }

    /// The step the cursor takes after the page's own key, with the row it carried, once asked.
    fn cursor_follows(&mut self) -> Option<Step> {
        None
    }

    /// Whether a blank line comes before every section's heading rather than before the first alone.
    fn headings_apart(&self) -> bool {
        false
    }

    /// The page's keys that step the cell under the cursor in a row of cells that step, less then more, where it has such rows.
    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        None
    }
}

/// One of a settings page's own keys: its binding, the rows it is offered on, and what it does there.
pub struct OwnOffer<F: 'static> {
    pub binding: &'static Binding,
    pub on: fn(&F, &App, Option<&Field>) -> bool,
    pub act: fn(&mut F, &mut App, &OwnKey<'_>),
}

/// A key offered wherever the cursor is.
pub fn on_any_row<F>(_form: &F, _app: &App, _row: Option<&Field>) -> bool {
    true
}

/// One of a page's own keys as pressed: its binding, the key's own name, and the row the cursor is on, where it is
/// on one.
#[derive(Clone, Copy)]
pub struct OwnKey<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub row: Option<&'a Field>,
    /// The cursor's place among the fields shown.
    pub place: usize,
}
