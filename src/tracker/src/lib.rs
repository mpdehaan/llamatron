// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's tracker: the text UI's pages, dialogs and keys, the document it edits with undo, and real-time playback.

pub mod app;
pub mod chord_text;
pub mod chord_tones;
pub mod components;
pub mod document;
pub mod drawing;
pub mod everywhere;
pub mod exporting;
pub mod forms;
pub mod heard_chords;
pub mod history;
pub mod instrument_sound;
pub mod keys;
pub mod keyswitches;
pub mod launch;
pub mod layout_checks;
pub mod lengths;
pub mod msgpack;
pub mod named_edits;
pub mod new_set;
pub mod page;
pub mod page_stack;
pub mod patterns;
pub mod preferences;
pub mod realtime;
pub mod scene_notes;
#[cfg(test)]
pub(crate) mod screen_reader;
pub mod screens;
pub mod settings;
pub mod silent_instruments;
pub mod sound_spec;
pub mod startup;
pub mod stepping;
pub mod style;
pub mod svg;
pub mod tables;
pub mod terminal;
pub mod text;
pub mod themes;
pub mod tour;
pub mod track_instrument;
pub mod uses;
pub mod version;
pub mod visualizers;
pub mod voice_leading;
pub mod wav;
pub mod widgets;

pub use tables::keybindings;
