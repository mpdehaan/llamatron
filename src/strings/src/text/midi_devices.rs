// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of the computer's MIDI devices: the fields of one's settings, and what is said of a device that cannot be
//! used.

/// The heading over the settings of a device's audio input.
pub const MSG_AUDIO_HEADING: &str = "Audio";
/// The fields of a device's settings.
pub const MSG_MIDI_DEVICE_LABEL: &str = "MIDI device";
pub const MSG_MIDI_CHANNEL_LABEL: &str = "MIDI channel";
pub const MSG_AUDIO_INPUT_LABEL: &str = "Audio input";
pub const MSG_INPUTS_LABEL: &str = "Inputs";
pub const MSG_FIRST_INPUT_LABEL: &str = "Input";
pub const MSG_GAIN_LABEL: &str = "Gain";
/// How many inputs a device plays into.
pub const MSG_MONO: &str = "Mono";
pub const MSG_STEREO: &str = "Stereo";
/// The live level of one of the inputs a device plays into, by the input's number.
pub const MSG_INPUT_LEVEL_LABEL: &str = "Level {number}";
/// What a device deleted from this computer's is.
pub const MSG_DEVICE_WHAT: &str = "global settings for {name}";
/// A track's Device where this computer has no device of that name.
pub const MSG_NOT_SET_UP: &str = "{name} (not set up)";

/// What the file of the devices says of a value or a layout it cannot read.
pub const ERR_NOT_DEVICES: &str = "expected a list of devices under devices at the top of the file";
pub const ERR_NOT_A_DEVICE: &str = "expected a device's settings, got {data!r}";
pub const ERR_MIDI_DEVICE_NOT_TEXT: &str =
    "midi_device must be the name of a MIDI output port, got {value!r}";
pub const ERR_BAD_MIDI_CHANNEL: &str =
    "midi_channel must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_AUDIO_INPUT_NOT_TEXT: &str =
    "audio_input must be the name of a sound input, got {value!r}";
pub const ERR_BAD_INPUTS: &str = "inputs must be one of: {choices}, got {value!r}";
pub const ERR_BAD_FIRST_INPUT: &str =
    "first_input must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_GAIN: &str = "gain must be an integer from {lowest} to {highest}, got {value!r}";
/// Why an audio input is not heard, and the title of the dialog that says so.
pub const ERR_INPUT_TITLE: &str = "Audio input not heard";
pub const ERR_INPUT_LOST: &str = "Audio input is not connected: {device}. MIDI is still sent.";
pub const ERR_INPUT_NOT_CONNECTED: &str = "Audio input is not connected: {device}";
pub const ERR_MIDI_NOT_CONNECTED: &str = "MIDI device is not connected: {device}";
/// What Measure Latency says while its notes play, and where none of them is heard.
pub const MSG_MEASURING: &str = "Measuring latency";
pub const MSG_NOTHING_HEARD: &str = "No sound at the audio input";
pub const ERR_INPUT_LACKS_CHANNELS: &str =
    "Maximum audio input exceeded on {device} (maximum {count})";
pub const ERR_INPUT_NOT_OPENED: &str = "Audio input cannot be opened ({device}): {problem}";
pub const ERR_INPUTS_NOT_ALLOWED: &str =
    "Audio inputs require Microphone access for llamatron (System Settings, Privacy & Security)";
pub const MSG_INPUT_IS_SILENT: &str = "Complete silence from audio input ({device}): Microphone access for llamatron may be off (System Settings, Privacy & Security)";
/// The same two, where llamatron was started from another app, which is the one to allow.
pub const ERR_INPUTS_NOT_ALLOWED_TO_APP: &str = "Audio inputs require Microphone access for {app}, which started llamatron (System Settings, Privacy & Security)";
pub const MSG_INPUT_IS_SILENT_THROUGH_APP: &str = "Complete silence from audio input ({device}): Microphone access for {app}, which started llamatron, may be off (System Settings, Privacy & Security)";
/// How many tracks of a set are not heard through their audio input, one and more.
pub static ERR_TRACKS_NEED_AUDIO_INPUT: &[&str] = &[
    "{count} track cannot be heard: audio input ({{device}}) is not connected",
    "{count} tracks cannot be heard: audio input ({{device}}) is not connected",
];
/// Why a device's latency cannot be measured.
pub const ERR_NO_MIDI_DEVICE: &str = "Device requires a MIDI device";
/// Why a device cannot be saved, chosen or deleted.
pub const ERR_DEVICE_USED_BY_TRACK: &str = "Device already in use: track ({name})";
pub const ERR_DEVICES_NOT_READ: &str =
    "Devices cannot be changed, {path} is not readable: {problem}";
