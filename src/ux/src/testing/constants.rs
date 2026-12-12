// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the tests find things by on the samples.

/// A track's and a scene's names in Arrange's sample, which the tests put the cursor on, and the name of that track's
/// page sample.
pub const SAMPLE_TRACK: &str = "chords";
pub const SAMPLE_SCENE: &str = "intro";
pub const SAMPLE_TRACK_PAGE: &str = "track_chords";
/// The first draw section's page sample, the Draws page with that section open.
pub const DRAWS_PAGE: &str = "draw_ad";
/// The Song mode's first row, which opens the set's own page, and that page's name.
pub const SET_GLOBAL: &str = "SET/GLOBAL";
pub const SET_PAGE: &str = "File/Global";
/// The keys of a page's file that hold its samples, a tab each or a view each.
pub const SAMPLE_LISTS: [&str; 2] = ["tabs", "views"];
