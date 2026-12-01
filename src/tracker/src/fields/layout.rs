// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page says it shows: its name, a list of names, its tabs of columns of fields, and its buttons. A
//! field is a setting of the page's owner, and says nothing else.

use crate::fields::field;
use crate::fields::name_list::NameList;
use crate::ui::app::App;
use crate::widgets::panels::tab_box;

/// One setting of the page's owner, shown, stepped, asked for, cleared and stored as its kind is.
pub struct Field {
    pub setting: &'static str,
}

impl Field {
    pub fn of(setting: &'static str) -> Field {
        Field { setting }
    }
}

/// The name a settings page shows first, which ENTER on it and the rename key ask a new one for: a setting of the
/// page's owner, or the name its owner is listed by in a section of the set, asked for under a prompt.
pub enum Name {
    Setting(&'static str),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

/// A column of a tab: its fields under a heading, where it has one.
pub struct Column {
    pub heading: Option<&'static str>,
    pub fields: Vec<Field>,
}

/// One tab of a page's tab box: columns of the owner's settings, or a tab that lays out its own fields, as a generator's
/// view does.
pub enum Tab {
    Columns {
        label: &'static str,
        columns: Vec<Column>,
    },
    Made(tab_box::Tab),
}

/// A button under the settings: how it looks, and what pressing it does.
pub struct Button<O> {
    pub face: field::Field,
    pub press: fn(&mut App, &O),
}

/// A settings page of an owner, top to bottom.
pub struct Layout<O> {
    pub name: Option<Name>,
    pub list: Option<NameList<O>>,
    /// The settings shown one under another, where the page shows them outside any tab.
    pub fields: Vec<Field>,
    pub tabs: Vec<Tab>,
    pub buttons: Vec<Button<O>>,
}

impl<O> Default for Layout<O> {
    fn default() -> Layout<O> {
        Layout {
            name: None,
            list: None,
            fields: Vec::new(),
            tabs: Vec::new(),
            buttons: Vec::new(),
        }
    }
}
