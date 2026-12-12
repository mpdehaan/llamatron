// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of settings pages: how they are built, drawn, changed and stored.

pub mod controls;
pub mod declared_page;
#[cfg(test)]
mod default_clear_tests;
pub(crate) mod dialog_fields;
pub mod field;
pub(crate) mod field_builder;
pub mod field_column;
pub mod field_page;
pub mod gauges;
pub(crate) mod handlers;
pub mod layout;
pub(crate) mod marked_choice;
pub mod name_list;
pub(crate) mod number_format;
pub mod pickers;
pub mod question;
pub mod setting_spec;
pub mod setting_specs;
pub mod settings_target;
pub mod tab_box;

pub use crate::fields::declared_page::SettingsPage;
pub use crate::fields::layout::{
    ButtonLayout, ColumnLayout, FieldLayout, NameLayout, PageLayout, TabLayout,
};
pub use crate::fields::name_list::{MoveModeState, NameList};
pub use crate::fields::settings_target::SettingsTarget;
