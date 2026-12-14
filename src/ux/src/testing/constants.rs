// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the tests find things by on the captures.

use llamatron_strings::text::window::MSG_WINDOW_FILE_SETTINGS_CAPTION;

/// A track's and a scene's names in Arrange's capture, which the tests put the cursor on, and the name of that track's
/// page capture.
pub const CAPTURE_TRACK: &str = "chords";
pub const CAPTURE_SCENE: &str = "intro";
pub const CAPTURE_TRACK_PAGE: &str = "track_chords";
/// A submixer's page capture, and its gauge that starts at none.
pub const MIXER_PAGE: &str = "mixer_mixer-1";
pub const AMOUNT: &str = "Amount";
/// The captures' first submixer's tab, whose fourth effect block's choice stands past the text UI's 80 columns.
pub const MIXER_1_TAB: &str = "Mixer 1";
pub const FOURTH_EFFECT: &str = "FX 4";
/// The choice of a kit's voice's model on a track's Oscillators tab, as the captures' drum kit shows it.
pub const KIT_VOICE_MODEL: &str = "Model";
/// The name the set's own page shows: its caption.
pub const SET_PAGE: &str = MSG_WINDOW_FILE_SETTINGS_CAPTION;
/// The keys of a page's file that hold its captures, a tab each or a view each.
pub const CAPTURE_LISTS: [&str; 2] = ["tabs", "views"];
/// Where the window's tests save the sets they open, in the top folder's scratch folder, which git ignores; the wizard
/// song's file there, and the seed it is written from.
pub const WINDOW_TESTS_FOLDER: &str = "../../scratch/window_tests";
pub const WIZARD_SET: &str = "wizard_song.yml";
pub const WIZARD_SEED: i64 = 1;
/// The words after each kind's name that name the generator of it a walk of every page adds.
pub const ADDED_GENERATOR: &str = "added";
/// The names Arrange's tests rename a track and a scene to.
pub const RENAMED_TRACK: &str = "renamed";
pub const RENAMED_SCENE: &str = "opening";
/// Where a pattern's page's tests put the cursor, the number they type where a munge asks one, the steps they size a
/// pattern to.
pub const MUNGED_STEP: usize = 2;
pub const MUNGE_NUMBER: i64 = 2;
pub const SIZED_STEPS: i64 = 3;
