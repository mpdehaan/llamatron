// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument: its settings, its sound engines, and its keyswitches.

pub struct InstrumentWords;

impl InstrumentWords {
    pub const SOUND_ENGINE: &'static str = "sound_engine";
    pub const DEVICE: &'static str = "device";
    pub const CHANNEL: &'static str = "channel";
    pub const GM_SOUND: &'static str = "gm_sound";
    /// Whether the glides of a MIDI instrument's steps play; a built-in synth keeps its Glide in its sound.
    pub const GLIDES: &'static str = "glides";
    pub const KEYSWITCHES: &'static str = "keyswitches";
    pub const KEYSWITCH_LEAD: &'static str = "keyswitch_lead";
    pub const LATENCY: &'static str = "latency";
    pub const SOUND: &'static str = "sound";
    pub(crate) const PREVIEW: &'static str = "preview";
    pub(crate) const PREVIEW_SCALE: &'static str = "preview_scale";
    pub const TRACK: &'static str = "track";
}

/// The words of the Speech oscillator type, removed, which files saved before 1.1.25 may hold and only their migration
/// reads: its type, and the gauges of its that the Mod Matrix moved.
pub(crate) struct RetiredSpeechWords;

impl RetiredSpeechWords {
    pub(crate) const SPEECH: &'static str = "speech";
    pub(crate) const MOVED: [&'static str; 7] =
        ["size", "pace", "consonants", "buzz", "breath", "clock", "width"];
}

/// The words of what makes an instrument's sound.
pub struct SoundEngineWords;

impl SoundEngineWords {
    pub(crate) const OFF: &'static str = "off";
    pub const MIDI: &'static str = "midi";
    pub const FLUIDSYNTH: &'static str = "fluidsynth";
    pub const BUILT_IN: &'static str = "built_in";
    pub(crate) const OTHER_TRACK: &'static str = "other_track";
}

pub struct KeyswitchWords;

impl KeyswitchWords {
    pub const NOTE: &'static str = "note";
}

pub const KEYSWITCH_SLOT_COUNT: i64 = 10;

pub static KEYSWITCH_SLOTS: &[i64] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
