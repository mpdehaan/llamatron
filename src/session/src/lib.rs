// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's session, shared by every front end: the open set with its playback, where the person is in it, and
//! what a page shows worked out from the set.

pub mod carried_row;
pub mod chord_dialog;
pub mod clipboard;
pub mod commands;
mod constants;
pub mod device_dialogs;
pub mod dialog_values;
pub mod dragging;
pub mod editing;
pub mod error;
pub mod exporting;
pub mod file_chooser;
mod heard_song;
pub mod history;
pub mod input;
pub mod keyboard;
pub mod keyswitch_dialog;
pub mod keyswitch_map;
pub mod launch;
mod movable_rows;
pub mod navigation;
pub mod open_dialog;
pub mod own_editor;
pub mod page_closing;
pub mod pattern_page;
pub mod picker_search;
pub mod playing;
pub mod plugin_load;
pub mod program_start;
pub mod prompts;
pub mod set_session;
pub mod settings_dialog;
pub mod status;
