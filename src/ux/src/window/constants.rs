// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own words a code reads, which no person sees.

/// The variables naming the folders a record of the window is written into (`llamatron-helper record-window`): one
/// file of descriptions a window test, and a picture of every stop of the tours; and how a record's line of the lights
/// starts, the lights following playback in real time.
pub const RECORD_VARIABLE: &str = "LLAMATRON_RECORD";
pub const PICTURES_VARIABLE: &str = "LLAMATRON_PICTURES";
pub const LIGHTS_ENTRY: &str = "lights";
/// The unit of the glass's style sheet's measures in character cells.
pub(crate) const CELLS_UNIT: &str = "ch";
/// The option of the window's command line that opens it on the stress table.
pub const STRESS_TABLE_OPTION: &str = "--stress-table";
/// What every option starts with, which a set's path never does.
pub(crate) const OPTION_START: &str = "--";
/// The keys that put a drum's note on a pattern's steps, by its letter.
pub(crate) const NOTE_LETTERS: &str = "abcdefg";
