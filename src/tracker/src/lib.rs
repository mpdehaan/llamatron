// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's tracker: the text UI's pages, dialogs and keys, the document it edits with undo, and real-time playback.

#![expect(
    special_module_name,
    reason = "the lint guards against a binary's main.rs declared as a module; main is the folder main/, and the \
              binary is src/bin/llamatron.rs"
)]

pub mod dialogs;
pub mod document;
pub mod fields;
pub mod keys;
pub mod main;
pub mod music;
pub mod page_core;
pub mod pages;
pub mod playback;
pub mod preferences;
pub mod screen;
pub mod tables;
#[cfg(test)]
pub(crate) mod testing;
pub mod version;
pub mod visualizers;
pub mod widgets;

pub use keys::bindings as keybindings;
