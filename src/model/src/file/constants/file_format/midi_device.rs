// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of the file of the computer's MIDI devices.

/// The words of the file and of each device it lists.
pub struct MidiDeviceWords;

impl MidiDeviceWords {
    pub const DEVICES: &'static str = "devices";
    pub const MIDI_DEVICE: &'static str = "midi_device";
    pub const MIDI_CHANNEL: &'static str = "midi_channel";
    pub const LATENCY: &'static str = "latency";
    pub const AUDIO_INPUT: &'static str = "audio_input";
    pub const INPUTS: &'static str = "inputs";
    pub const FIRST_INPUT: &'static str = "first_input";
    pub const GAIN: &'static str = "gain";
}

/// How many of an interface's inputs a device plays into.
pub struct InputWidthWords;

impl InputWidthWords {
    pub const MONO: &'static str = "mono";
    pub const STEREO: &'static str = "stereo";
}
