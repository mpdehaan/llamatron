// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page says it shows: its name, a list of names, its tabs of columns of fields, and its buttons. A
//! field is a setting of the page's target, and says nothing else.

use crate::fields::name_list::NameList;
use crate::fields::{field, tab_box};
use crate::page_core::app::App;

/// One setting of the page's target, shown, stepped, asked for, cleared and stored as its kind is.
pub struct FieldLayout {
    pub setting: &'static str,
}

impl FieldLayout {
    pub fn of(setting: &'static str) -> FieldLayout {
        FieldLayout { setting }
    }
}

/// The name a settings page shows first, which ENTER on it and the rename key ask a new one for: a setting of the
/// page's target, or the name its target is listed by in a section of the set, asked for under a prompt.
pub enum NameLayout {
    Setting(&'static str),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

/// A column of a tab: its fields under a heading, where it has one.
pub struct ColumnLayout {
    pub heading: Option<&'static str>,
    pub fields: Vec<FieldLayout>,
}

/// One tab of a page's tab box: columns of the target's settings, or a tab that lays out its own fields, as a generator's
/// view does.
pub enum TabLayout {
    Columns {
        label: &'static str,
        columns: Vec<ColumnLayout>,
    },
    Custom(tab_box::Tab),
}

/// A button under the settings: how it looks, and what pressing it does.
pub struct ButtonLayout<T> {
    pub face: field::Field,
    pub press: fn(&mut App, &T),
}

/// A settings page of a target, top to bottom.
pub struct PageLayout<T> {
    pub name: Option<NameLayout>,
    pub list: Option<NameList<T>>,
    /// The settings shown one under another, where the page shows them outside any tab.
    pub fields: Vec<FieldLayout>,
    pub tabs: Vec<TabLayout>,
    pub buttons: Vec<ButtonLayout<T>>,
}

impl<T> Default for PageLayout<T> {
    fn default() -> PageLayout<T> {
        PageLayout {
            name: None,
            list: None,
            fields: Vec::new(),
            tabs: Vec::new(),
            buttons: Vec::new(),
        }
    }
}
