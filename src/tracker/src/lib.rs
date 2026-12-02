// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's tracker: the text UI's pages, dialogs and keys, the document it edits with undo, and real-time playback.

pub mod dialogs;
pub mod document;
pub mod fields;
pub mod keys;
pub mod music;
pub mod pages;
pub mod playback;
pub mod preferences;
pub mod screen;
pub mod settings;
pub mod tables;
#[cfg(test)]
pub(crate) mod testing;
pub mod track_instrument;
pub mod ui;
pub mod version;
pub mod visualizers;
pub mod widgets;

pub use tables::keybindings;
