// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes what a settings page contains.

use crate::fields::name_list::NameList;
use crate::fields::{field, tab_box};
use crate::page_core::app::App;

pub struct FieldLayout {
    pub setting: &'static str,
}

impl FieldLayout {
    pub fn new(setting: &'static str) -> FieldLayout {
        FieldLayout { setting }
    }
}

pub enum NameLayout {
    Setting(&'static str),
    Listed {
        section: &'static str,
        name: String,
        prompt: &'static str,
    },
}

pub struct ColumnLayout {
    pub heading: Option<&'static str>,
    pub fields: Vec<FieldLayout>,
}

pub enum TabLayout {
    Columns {
        label: &'static str,
        columns: Vec<ColumnLayout>,
    },
    Custom(tab_box::Tab),
}

pub struct ButtonLayout<T> {
    pub face: field::Field,
    pub press: fn(&mut App, &T),
}

pub struct PageLayout<T> {
    pub name: Option<NameLayout>,
    pub list: Option<NameList<T>>,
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
