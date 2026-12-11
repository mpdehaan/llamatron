// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's settings, and the step sizes, times and time signatures a set or a song chooses from.

pub struct SongWords;

impl SongWords {
    pub const TEMPO: &'static str = "tempo";
    pub const TIME_SIGNATURE: &'static str = "time_signature";
    pub const ENTRY_SIZE: &'static str = "entry_size";
    pub const SCALE: &'static str = "scale";
    pub const GROOVE: &'static str = "groove";
    pub const GENRE: &'static str = "genre";
    pub const SUBGENRE: &'static str = "subgenre";
    pub const LIVE_RESPONSIVENESS: &'static str = "live_responsiveness";
    pub const VISUALIZER: &'static str = "visualizer";
    pub const PREVIEW_INSTRUMENT: &'static str = "preview_instrument";
    pub const WIZARD: &'static str = "wizard";
    /// The song's four submixers, a list of each one's settings, and the master mixer's settings.
    pub const MIXERS: &'static str = "mixers";
    pub const MASTER: &'static str = "master";
}

/// A mixer's own settings, as a submixer or the master holds them.
pub struct MixerWords;

impl MixerWords {
    pub const VOLUME: &'static str = "volume";
    /// Whether a submixer is silent, true or false.
    pub const MUTE: &'static str = "mute";
    pub const CHARACTER: &'static str = "character";
    pub const EFFECTS: &'static str = "effects";
}

pub struct LiveResponsivenessWords;

impl LiveResponsivenessWords {
    pub const NEXT_BAR: &'static str = "next_bar";
    pub const CLIP_RESTART: &'static str = "clip_restart";
    pub const ASAP: &'static str = "asap";
}

pub static LIVE_RESPONSIVENESSES: &[&str] = &["next_bar", "clip_restart", "asap"];

pub static VISUALIZER_NAMES: &[&str] = &[
    "lava_lamp",
    "piano_roll",
    "spectrum",
    "llamas",
    "hypercube",
    "pipes",
    "plasma",
    "maze",
    "mystify",
    "laser_llama",
    "mandelbrot",
    "digital_rain",
    "cycle",
];

pub static STEP_SIZE_CHOICES: &[&str] = &["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1"];

pub const ONE_BAR_WRITTEN: &str = "1 bar";

pub const BARS_WRITTEN: &str = "{count} bars";

/// The triplet and dotted lengths a time setting offers, as a file writes them.
pub struct TimeLengthWords;

impl TimeLengthWords {
    pub const SIXTEENTH_TRIPLET: &'static str = "1/24";
    pub const DOTTED_SIXTEENTH: &'static str = "3/32";
    pub const EIGHTH_TRIPLET: &'static str = "1/12";
    pub const DOTTED_EIGHTH: &'static str = "3/16";
    pub const QUARTER_TRIPLET: &'static str = "1/6";
}

pub static TIME_CHOICES: &[&str] = &[
    "1/64",
    "1/32",
    "1/16",
    TimeLengthWords::SIXTEENTH_TRIPLET,
    TimeLengthWords::DOTTED_SIXTEENTH,
    "1/8",
    TimeLengthWords::EIGHTH_TRIPLET,
    TimeLengthWords::DOTTED_EIGHTH,
    "1/4",
    TimeLengthWords::QUARTER_TRIPLET,
    "1/2",
    "1 bar",
    "2 bars",
    "4 bars",
    "8 bars",
    "16 bars",
];

pub static TIME_SIGNATURE_CHOICES: &[&str] =
    &["2/4", "3/4", "4/4", "5/4", "6/8", "7/8", "9/8", "12/8"];
