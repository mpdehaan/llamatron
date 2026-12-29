// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's settings and its types.

pub struct TrackWords;

impl TrackWords {
    pub const NAME: &'static str = "name";
    pub const TRACK_TYPE: &'static str = "track_type";
    pub const MUTE: &'static str = "mute";
    pub const SOLO: &'static str = "solo";
    pub const CC: &'static str = "cc";
    pub const GROOVE: &'static str = "groove";
    pub const INSTRUMENT: &'static str = "instrument";
    pub const ACCENT: &'static str = "accent";
    pub const VELOCITY: &'static str = "velocity";
    pub const CHAINS: &'static str = "chains";
    pub const BUILT_IN: &'static str = "built_in";
}

/// The words of the types of track.
pub struct TrackTypeWords;

impl TrackTypeWords {
    pub const NORMAL: &'static str = "normal";
    pub const DRUM: &'static str = "drum";
    pub const KIT: &'static str = "kit";
}
