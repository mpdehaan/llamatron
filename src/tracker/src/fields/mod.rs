// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Everything that makes a settings page's fields. A page names its target and lays out fields, each a setting of that
//! target (`layout`, `declared_page`, `settings_target`); each is built from its setting's schema and how it is presented
//! (`built`, `presentation`, `presented`), with a list of names and the pickers of a name among them; a field is a
//! record of what it shows and what its keys do (`field`, `handlers`), whose control (`controls`) draws its row and
//! says what each key makes of it. Fields stand in a column (`field_column`) or in the columns of a box of tabs
//! (`tab_box`). The settings page that shows them, moves its cursor and answers its keys is `field_page`.

pub mod controls;
pub mod declared_page;
pub mod field;
pub(crate) mod field_builder;
pub mod field_column;
pub mod field_page;
pub mod gauges;
pub(crate) mod handlers;
pub mod layout;
pub mod name_list;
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
