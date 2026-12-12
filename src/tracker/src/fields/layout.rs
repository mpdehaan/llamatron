// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes what a settings page contains.

use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::setting_declaration::SettingId;

use crate::fields::name_list::NameList;
use crate::fields::settings_target::SettingsTarget;
use crate::fields::{field, tab_box};
use crate::prelude::*;

/// A setting a page shows, by its target's key: a moved object's typed key, else the setting's name in the file.
pub(crate) struct FieldLayout<K = &'static str> {
    pub(crate) setting: K,
}

impl<K> FieldLayout<K> {
    pub(crate) fn new(setting: K) -> FieldLayout<K> {
        FieldLayout { setting }
    }
}

pub(crate) enum NameLayout<K = &'static str> {
    Setting(K),
    Listed { section: &'static str, name: String, prompt: &'static str },
}

pub(crate) struct ColumnLayout<K = &'static str> {
    pub(crate) heading: Option<&'static str>,
    pub(crate) fields: Vec<FieldLayout<K>>,
}

pub(crate) enum TabLayout<K = &'static str> {
    /// A tab's fields above its columns, and its columns.
    Columns {
        label: &'static str,
        top: Vec<FieldLayout<K>>,
        columns: Vec<ColumnLayout<K>>,
    },
    Custom(tab_box::FieldTab),
}

impl TabLayout<SettingId> {
    /// A tab as a described object places its keys on it.
    pub(crate) fn placed(tab: SettingsTab) -> TabLayout<SettingId> {
        let column = |(heading, ids): (Option<&'static str>, Vec<SettingId>)| ColumnLayout {
            heading,
            fields: ids.into_iter().map(FieldLayout::new).collect(),
        };
        TabLayout::Columns {
            label: tab.label,
            top: tab.top.into_iter().map(FieldLayout::new).collect(),
            columns: tab.columns.into_iter().map(column).collect(),
        }
    }
}

pub(crate) struct ButtonLayout<T> {
    pub(crate) face: field::Field,
    pub(crate) press: fn(&mut App, &T),
}

pub(crate) struct PageLayout<T: SettingsTarget> {
    pub(crate) name: Option<NameLayout<T::SettingId>>,
    pub(crate) list: Option<NameList<T>>,
    pub(crate) fields: Vec<FieldLayout<T::SettingId>>,
    pub(crate) tabs: Vec<TabLayout<T::SettingId>>,
    pub(crate) buttons: Vec<ButtonLayout<T>>,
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
