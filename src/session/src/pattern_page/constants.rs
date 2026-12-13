// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words a pattern's page knows its steps' sections by, which the open sections are remembered by, and the
//! measures of its drawing.

use llamatron_model::objects::generators::constants::generators;

pub const ADVANCED: &str = "advanced";
pub const BASICS: &str = "basics";
pub const CHORD_SECTION: &str = "chord_section";
pub const DRAW_APPLY: &str = "draw_apply";
pub const KEYSWITCH_SECTION: &str = "keyswitch_section";
pub const MUTE_WHEN: &str = "mute_when";
pub const RESTART_WHEN: &str = "restart_when";
pub const STOP_WHEN: &str = "stop_when";

/// The sections of the steps open as the program starts.
pub const OPEN_AT_START: [&str; 2] = [BASICS, generators::TIMING];

/// The notes of a scale of seven, the rows of the Degree gauge before the page is laid out.
pub const DIATONIC_NOTES: usize = 7;
/// The lines of the piano roll's body besides its pitch rows.
pub const LINES_AROUND_ROWS: usize = 7;
/// The lines between a grid and the line under it that describes the cursor's step.
pub const LINES_AFTER_GRID: usize = 2;
/// The octave a scale's notes are spelled in, before their own octave is added.
pub const REFERENCE_OCTAVE: i64 = 5;
