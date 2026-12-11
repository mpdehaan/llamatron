// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample pages' files and the stress table's size.

/// The folder of the sample pages, read where the program is started from its source.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

pub const TOP_BAR: &str = "top_bar.json";
pub const INFO_BAR_REFUSAL: &str = "info_bar_refusal.json";
pub const ARRANGE: &str = "arrange.json";
pub const TRACK_SETTINGS: &str = "track_settings.json";
pub const TRACK_MIDI_CCS: &str = "track_midi_ccs.json";
pub const TRACK_CHORDS: &str = "track_chords.json";
pub const TRACK_ARP: &str = "track_arp.json";
pub const TRACK_ACCOMPANIMENT: &str = "track_accompaniment.json";
pub const TRACK_MUSICIAN: &str = "track_musician.json";
pub const TRACK_TIMING: &str = "track_timing.json";
pub const TRACK_PHRASING: &str = "track_phrasing.json";
pub const TRACK_MORE_GENERATORS: &str = "track_more_generators.json";
pub const CLIP_SETTINGS: &str = "clip_settings.json";
pub const SIDEBAR_PATTERNS: &str = "sidebar_patterns.json";
pub const LIGHTS: &str = "lights.json";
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

/// A gauge on a sample moves by a twentieth of its track a step, and shows its value as a whole percent.
pub const GAUGE_STEPS: f64 = 20.0;
pub const PERCENT: f64 = 100.0;
