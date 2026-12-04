// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit: the settings of a kit pattern's sounds and of a kit's voices, and the General MIDI numbers of drum sounds.

pub struct KitVoiceSetting;

impl KitVoiceSetting {
    pub const SOUND: &'static str = "sound";
    pub const NAME: &'static str = "name";
    pub const NOTE: &'static str = "note";
    pub const LEVEL: &'static str = "level";
    pub const PAN: &'static str = "pan";
}

/// The General MIDI numbers of the drums that MechaDrum's voices start as.
pub struct GmDrum;

impl GmDrum {
    pub const KICK_2: i64 = 35;
    pub const KICK: i64 = 36;
    pub const RIM: i64 = 37;
    pub const SNARE: i64 = 38;
    pub const CLAP: i64 = 39;
    pub const CLOSED_HAT: i64 = 42;
    pub const LOW_TOM: i64 = 45;
    pub const OPEN_HAT: i64 = 46;
    pub const MID_TOM: i64 = 47;
    pub const HIGH_TOM: i64 = 50;
    pub const COWBELL: i64 = 56;
    pub const HIGH_CONGA: i64 = 63;
}

pub const LOWEST_GM_DRUM: i64 = GmDrum::KICK_2;
pub const HIGHEST_GM_DRUM: i64 = 81;

/// The sound each of MechaDrum's twelve voices plays, in the voices' order.
pub static MECHADRUM_SOUNDS: &[i64] = &[
    GmDrum::KICK,
    GmDrum::KICK_2,
    GmDrum::SNARE,
    GmDrum::HIGH_CONGA,
    GmDrum::LOW_TOM,
    GmDrum::MID_TOM,
    GmDrum::HIGH_TOM,
    GmDrum::CLOSED_HAT,
    GmDrum::OPEN_HAT,
    GmDrum::RIM,
    GmDrum::CLAP,
    GmDrum::COWBELL,
];
