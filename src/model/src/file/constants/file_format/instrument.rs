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
    /// The lines a speech synth says as its instrument is tried.
    pub(crate) const PREVIEW_WORDS: &'static str = "preview_words";
    pub(crate) const PREVIEW: &'static str = "preview";
    pub(crate) const PREVIEW_SCALE: &'static str = "preview_scale";
    pub const TRACK: &'static str = "track";
    /// A plugin instrument's plugin, by its folder's name without `.vst3`; its class's ID as 32 hexadecimal digits;
    /// and the two blocks of its saved state, its sound engine's and its controls', each base64.
    pub const PLUGIN: &'static str = "plugin";
    pub const PLUGIN_CLASS: &'static str = "plugin_class";
    pub const COMPONENT_STATE: &'static str = "component_state";
    pub const CONTROLLER_STATE: &'static str = "controller_state";
}

/// The words of what makes an instrument's sound.
pub struct SoundEngineWords;

impl SoundEngineWords {
    pub(crate) const OFF: &'static str = "off";
    pub const MIDI: &'static str = "midi";
    pub const FLUIDSYNTH: &'static str = "fluidsynth";
    pub const BUILT_IN: &'static str = "built_in";
    pub(crate) const OTHER_TRACK: &'static str = "other_track";
    pub const PLUGIN: &'static str = "plugin";
}

pub struct KeyswitchWords;

impl KeyswitchWords {
    pub const NOTE: &'static str = "note";
}

pub const KEYSWITCH_SLOT_COUNT: i64 = 10;

pub static KEYSWITCH_SLOTS: &[i64] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
