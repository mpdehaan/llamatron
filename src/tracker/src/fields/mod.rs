// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of settings pages: how they are built, drawn, changed and stored.

pub(crate) mod controls;
pub(crate) mod declared_page;
#[cfg(test)]
mod default_clear_tests;
pub(crate) mod dialog_fields;
pub(crate) mod field;
pub(crate) mod field_builder;
pub(crate) mod field_column;
pub(crate) mod field_page;
pub(crate) mod gauges;
pub(crate) mod handlers;
pub(crate) mod layout;
pub(crate) mod name_list;
pub(crate) mod number_format;
pub(crate) mod pickers;
pub(crate) mod question;
pub(crate) mod setting_spec;
pub(crate) mod setting_specs;
pub(crate) mod settings_target;
pub(crate) mod tab_box;

pub(crate) use crate::fields::declared_page::SettingsPage;
pub(crate) use crate::fields::layout::{
    ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, TabLayout,
};
pub(crate) use crate::fields::name_list::{MoveModeState, NameList};
pub(crate) use crate::fields::settings_target::SettingsTarget;
