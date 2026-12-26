// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's settings, and the step sizes, times and time signatures a set or a song chooses from.

pub struct SongWords;

impl SongWords {
    pub const TEMPO: &'static str = "tempo";
    pub const TIME_SIGNATURE: &'static str = "time_signature";
    pub const SCALE: &'static str = "scale";
    pub const GROOVE: &'static str = "groove";
    pub const DEFAULT_VELOCITY: &'static str = "default_velocity";
    pub const GENRE: &'static str = "genre";
    pub const SUBGENRE: &'static str = "subgenre";
    pub const LIVE_RESPONSIVENESS: &'static str = "live_responsiveness";
    pub const PREVIEW_INSTRUMENT: &'static str = "preview_instrument";
    pub const WIZARD: &'static str = "wizard";
}

pub struct LiveResponsivenessWords;

impl LiveResponsivenessWords {
    pub const NEXT_BAR: &'static str = "next_bar";
    pub const CLIP_RESTART: &'static str = "clip_restart";
    pub const ASAP: &'static str = "asap";
}

/// A count of bars as files saved before 1.1.24 write it in words: one bar, and more.
pub const BAR_WRITTEN: &str = "{count} bar";
pub const BARS_WRITTEN: &str = "{count} bars";

pub static TIME_SIGNATURE_CHOICES: &[&str] =
    &["2/4", "3/4", "4/4", "5/4", "6/8", "7/8", "9/8", "12/8"];
