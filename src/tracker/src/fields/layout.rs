// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a settings page says it shows: its name, a list of names, its tabs of columns of fields, and its buttons. A
//! field is a setting of the page's owner, and says nothing else.

use crate::fields::field;
use crate::fields::name_list::NameList;
use crate::fields::owner::Owner;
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
pub struct Button {
    pub face: field::Field,
    pub press: fn(&mut App, &Owner),
}

/// A settings page, top to bottom.
#[derive(Default)]
pub struct Layout {
    pub name: Option<Field>,
    pub list: Option<NameList>,
    pub tabs: Vec<Tab>,
    pub buttons: Vec<Button>,
}
