// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample pages' files and the stress table's size.

/// The folder of the sample pages, read where the program is started from its source.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
/// The folder the samples made from the tracker's own screens are written into, which git leaves out
/// (`llamatron-window-samples`, run when the window is built and before its tests), and its folder of the objects'
/// pages, a file an object.
/// The set the samples are made from, which the window opens until the samples go.
pub const SAMPLE_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/by_genre/video_game/duck_blur.yml");
pub const MADE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scratch/window_samples");
pub const PAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scratch/window_samples/pages");

pub const TOP_BAR: &str = "top_bar.json";
pub const INFO_BAR_REFUSAL: &str = "info_bar_refusal.json";
pub const SIDEBAR: &str = "sidebar.json";
pub const LIGHTS: &str = "lights.json";
/// The tracker's About dialog's lines, which Help's About tab shows.
pub const ABOUT: &str = "about.json";
/// The tracker's splash, frame by frame, made beside the sidebar's lists.
pub const SPLASH: &str = "splash.json";
/// What ends every sample file's name; a sample is named on the command line without it.
pub const FIXTURE_EXTENSION: &str = ".json";
/// The stress table's name on the command line, beside the sample files'.
pub const STRESS_TABLE: &str = "stress_table";

/// The window's options: open on a named sample; list the samples with what each shows.
pub const SAMPLE_OPTION: &str = "--sample";
pub const LIST_SAMPLES_OPTION: &str = "--list-samples";

/// The stress table: 1,300 cells, every one of which changes on any key.
pub const STRESS_ROWS: u32 = 50;
pub const STRESS_COLUMNS: u32 = 26;
/// The stress table's columns are headed by letters, from this one on.
pub const STRESS_FIRST_COLUMN: char = 'A';
/// The first of the stress table's targets, past every sample file's.
pub const STRESS_FIRST_TARGET: u32 = 5000;
/// Each cell shows a number of three digits, counting on as keys are pressed.
pub const STRESS_VALUES: u32 = 1000;
pub const STRESS_CELL_CELLS: u32 = 3;
/// The first of the sidebar's rows' targets, past every page's.
pub const SIDEBAR_FIRST_ROW: u32 = 20000;
/// The first of a picker's rows' targets, past the sidebar's.
pub const PICKER_FIRST_ROW: u32 = 21000;

/// A gauge on a sample moves by a twentieth of its track a step, and shows its value as a whole percent.
pub const GAUGE_STEPS: f64 = 20.0;
pub const PERCENT: f64 = 100.0;

/// The unit of the glass's style sheet's measures in character cells.
pub const CELLS_UNIT: &str = "ch";
