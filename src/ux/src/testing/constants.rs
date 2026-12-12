// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the tests find things by on the samples.

use llamatron_strings::text::window::MSG_WINDOW_FILE_SETTINGS_CAPTION;

/// A track's and a scene's names in Arrange's sample, which the tests put the cursor on, and the name of that track's
/// page sample.
pub const SAMPLE_TRACK: &str = "chords";
pub const SAMPLE_SCENE: &str = "intro";
pub const SAMPLE_TRACK_PAGE: &str = "track_chords";
/// The first draw section's page sample, the Draws page with that section open.
pub const DRAWS_PAGE: &str = "draw_ad";
/// The name the set's own page shows: its caption.
pub const SET_PAGE: &str = MSG_WINDOW_FILE_SETTINGS_CAPTION;
/// The keys of a page's file that hold its samples, a tab each or a view each.
pub const SAMPLE_LISTS: [&str; 2] = ["tabs", "views"];
