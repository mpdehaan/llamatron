// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections of a pattern's steps open at first, and the measures of its drawing.

use llamatron_model::constants::row_sections::BASICS;
use llamatron_model::objects::generators::constants::generators;

/// The sections of the steps open as the program starts.
pub const OPEN_AT_START: [&str; 2] = [BASICS, generators::TIMING];

/// The lines of the piano roll's body besides its pitch rows.
pub const LINES_AROUND_ROWS: usize = 7;
/// The lines between a grid and the line under it that describes the cursor's step.
pub const LINES_AFTER_GRID: usize = 2;
/// The octave a scale's notes are spelled in, before their own octave is added.
pub const REFERENCE_OCTAVE: i64 = 5;
