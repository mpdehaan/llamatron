// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument: its settings, its kinds and roles, and its keyswitches.

pub struct InstrumentSetting;

impl InstrumentSetting {
    pub const DEVICE: &'static str = "device";
    pub const CHANNEL: &'static str = "channel";
    pub const GM_SOUND: &'static str = "gm_sound";
    pub const PAN: &'static str = "pan";
    /// The submixer a built-in instrument plays into, counted from 1.
    pub const MIXER: &'static str = "mixer";
    /// Whether the glides of a MIDI instrument's steps play; a built-in synth keeps its Glide in its sound.
    pub const GLIDES: &'static str = "glides";
    pub const KEYSWITCHES: &'static str = "keyswitches";
    pub const KEYSWITCH_LEAD: &'static str = "keyswitch_lead";
    pub const DEFAULT_VELOCITY: &'static str = "default_velocity";
    pub const ACCENT: &'static str = "accent";
    pub const VELOCITY: &'static str = "velocity";
    pub const KIND: &'static str = "kind";
    pub const LATENCY: &'static str = "latency";
    pub const SOUND: &'static str = "sound";
    pub const PREVIEW: &'static str = "preview";
    pub const PREVIEW_SCALE: &'static str = "preview_scale";
    pub const ROLE: &'static str = "role";
    pub const TRACK: &'static str = "track";
}

pub struct InstrumentRole;

impl InstrumentRole {
    pub const NORMAL: &'static str = "normal";
    pub const PERCUSSION: &'static str = "percussion";
}

pub struct InstrumentKind;

impl InstrumentKind {
    pub const OFF: &'static str = "off";
    pub const MIDI: &'static str = "midi";
    pub const BUILT_IN: &'static str = "built_in";
    pub const OTHER_TRACK: &'static str = "other_track";
}

pub static INSTRUMENT_KINDS: &[&str] = &[
    InstrumentKind::OFF,
    InstrumentKind::MIDI,
    InstrumentKind::BUILT_IN,
    InstrumentKind::OTHER_TRACK,
];

pub static INSTRUMENT_ROLES: &[&str] = &["normal", "percussion"];

pub struct KeyswitchSetting;

impl KeyswitchSetting {
    pub const NAME: &'static str = "name";
    pub const NOTE: &'static str = "note";
}

pub const KEYSWITCH_SLOT_COUNT: i64 = 10;

pub static KEYSWITCH_SLOTS: &[i64] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

pub const FLUIDSYNTH_DEVICE: &str = "*FluidSynth";
