// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The UI library's one entry point: what a page needs to say what it shows. A settings page names its owner and lays
//! out fields, each a setting of that owner; the library shows, steps, asks for, clears and stores each one.

pub(crate) mod built;
pub mod layout;
pub mod name_list;
pub mod owner;
pub mod pickers;
pub mod presentation;
pub mod settings_page;

pub use crate::kit::layout::{Button, Column, Field, Layout, Tab};
pub use crate::kit::name_list::{Moving, NameList};
pub use crate::kit::owner::Owner;
pub use crate::kit::settings_page::SettingsPage;
