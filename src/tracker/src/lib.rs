// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's tracker: its pages, dialogs, keys, undo and playback.

#![expect(
    special_module_name,
    reason = "the lint guards against a binary's main.rs declared as a module; main is the folder main/, and the \
              binary is src/bin/llamatron.rs"
)]

pub mod constants;
pub mod dialogs;
pub mod document;
pub(crate) mod fields;
pub mod keys;
pub mod main;
pub mod music;
pub mod page_core;
pub(crate) mod pages;
pub mod playback;
pub(crate) mod prelude;
pub mod screen;
pub(crate) mod tables;
#[cfg(test)]
pub(crate) mod testing;
pub mod version;
pub mod visualizers;
pub mod widgets;

pub use keys::bindings as keybindings;
pub use widgets::panels::title_card::title_levels;
