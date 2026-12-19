// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set: its sections, its own settings, how octaves are labeled, and the file's layout.

/// The extensions a set file's name ends with: the first, the one a typed name is given and the only one Open's chooser
/// takes, then the other a typed name may end with.
pub const SET_EXTENSIONS: [&str; 2] = ["yml", "yaml"];

pub struct SetSectionWords;

impl SetSectionWords {
    pub const SCALES: &'static str = "scales";
    pub const PATTERNS: &'static str = "patterns";
    pub const TRACKS: &'static str = "tracks";
    pub const GROOVES: &'static str = "grooves";
    pub const DRAWS: &'static str = "draws";
    pub const SONGS: &'static str = "songs";
    pub const SCENES: &'static str = "scenes";
}

pub struct SetlistWords;

impl SetlistWords {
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
    pub const GENERATOR_ORDER: &'static str = "generator_order";
    pub const EMPTY_PATTERN_GROUPS: &'static str = "empty_pattern_groups";
    pub const PROTECTED: &'static str = "protected";
    pub const MIDI_INPUT: &'static str = "midi_input";
    pub const MIDI_INPUT_CHANNEL: &'static str = "midi_input_channel";
    pub const MIDI_RECORDING: &'static str = "midi_recording";
    pub const AUDITION_NOTES: &'static str = "audition_notes";
    pub const CHORDS_ENABLED: &'static str = "chords_enabled";
}

/// How a MIDI keyboard's keys write into the pattern editor: not at all, at the cursor moving it on, or at the cursor
/// alone.
pub struct MidiRecordingWords;

impl MidiRecordingWords {
    pub const OFF: &'static str = "off";
    pub const STEP: &'static str = "step";
    pub const STEP_CONTINUOUS: &'static str = "step_continuous";
    pub const CURSOR: &'static str = "cursor";
}

pub struct OctaveLabelsWords;

impl OctaveLabelsWords {
    pub const LIVE: &'static str = "live";
    pub const LLAMATRON: &'static str = "llamatron";
}

pub const LIVE_OCTAVE_OFFSET: i64 = 2;

pub struct FileLayout;

impl FileLayout {
    pub const NAME: &'static str = "name";
    pub const KIND: &'static str = "kind";
    pub const GENERATORS: &'static str = "generators";
    pub const CLIPS: &'static str = "clips";
    pub const ID: &'static str = "id";
}
