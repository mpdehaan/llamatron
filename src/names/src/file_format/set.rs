// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set: its sections, its own settings, how octaves are labeled, and the file's layout.

pub struct Section;

impl Section {
    pub const SCALES: &'static str = "scales";
    pub const PATTERNS: &'static str = "patterns";
    pub const TRACKS: &'static str = "tracks";
    pub const CHAINS: &'static str = "chains";
    pub const GROOVES: &'static str = "grooves";
    pub const INSTRUMENTS: &'static str = "instruments";
    pub const DRAWS: &'static str = "draws";
    pub const SONGS: &'static str = "songs";
    pub const SCENES: &'static str = "scenes";
}

pub struct SetlistSetting;

impl SetlistSetting {
    pub const VERSION: &'static str = "version";
    pub const TITLE: &'static str = "title";
    pub const AUTHOR: &'static str = "author";
    pub const DESCRIPTION: &'static str = "description";
    pub const NOTES: &'static str = "notes";
    pub const STEP_SIZE: &'static str = "step_size";
    pub const DEFAULT_OCTAVE: &'static str = "default_octave";
    pub const DEFAULT_DRUM_OCTAVE: &'static str = "default_drum_octave";
    pub const OCTAVE_LABELS: &'static str = "octave_labels";
    pub const DEFAULT_FOLLOW_ACTION: &'static str = "default_follow_action";
    pub const REAL_TIME: &'static str = "real_time";
    pub const VISUALIZER: &'static str = "visualizer";
    pub const HIDDEN_VISUALIZERS: &'static str = "hidden_visualizers";
    pub const GENERATOR_ORDER: &'static str = "generator_order";
    pub const PROTECTED: &'static str = "protected";
}

pub const OPEN_GENERATOR_TYPES: &str = "open_generator_types";

pub struct OctaveLabels;

impl OctaveLabels {
    pub const LIVE: &'static str = "live";
    pub const LLAMATRON: &'static str = "llamatron";
}

pub static OCTAVE_LABEL_CHOICES: &[&str] = &["live", "llamatron"];

pub const LIVE_OCTAVE_OFFSET: i64 = 2;

pub static OCTAVE_LABEL_OFFSETS: &[(&str, i64)] = &[("live", 2), ("llamatron", 0)];

pub struct FileLayout;

impl FileLayout {
    pub const NAME: &'static str = "name";
    pub const KIND: &'static str = "kind";
    pub const GENERATORS: &'static str = "generators";
    pub const CHAIN: &'static str = "chain";
    pub const CLIPS: &'static str = "clips";
    pub const TRACK: &'static str = "track";
}
