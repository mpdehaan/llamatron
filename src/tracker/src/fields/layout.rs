// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes what a settings page contains.

use crate::fields::name_list::NameList;
use crate::fields::settings_target::SettingsTarget;
use crate::fields::{field, tab_box};
use crate::page_core::app::App;

/// A setting a page shows, by its target's key: a moved object's typed key, else the setting's name in the file.
pub struct FieldLayout<K = &'static str> {
    pub setting: K,
}

impl<K> FieldLayout<K> {
    pub fn new(setting: K) -> FieldLayout<K> {
        FieldLayout { setting }
    }
}

pub enum NameLayout<K = &'static str> {
    Setting(K),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

pub struct ColumnLayout<K = &'static str> {
    pub heading: Option<&'static str>,
    pub fields: Vec<FieldLayout<K>>,
}

pub enum TabLayout<K = &'static str> {
    Columns {
        label: &'static str,
        columns: Vec<ColumnLayout<K>>,
    },
    Custom(tab_box::Tab),
}

pub struct ButtonLayout<T> {
    pub face: field::Field,
    pub press: fn(&mut App, &T),
}

pub struct PageLayout<T: SettingsTarget> {
    pub name: Option<NameLayout<T::Key>>,
    pub list: Option<NameList<T>>,
    pub fields: Vec<FieldLayout<T::Key>>,
    pub tabs: Vec<TabLayout<T::Key>>,
    pub buttons: Vec<ButtonLayout<T>>,
}

impl<T: SettingsTarget> Default for PageLayout<T> {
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
