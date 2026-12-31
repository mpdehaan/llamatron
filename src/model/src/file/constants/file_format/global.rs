// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The global settings' file: its settings' words, and the words of how a MIDI keyboard's keys write.

pub struct GlobalWords;

impl GlobalWords {
    pub const AUDIO_OUTPUT: &'static str = "audio_output";
    pub const AUDIO_OUTPUT_PAIR: &'static str = "audio_output_pair";
    pub const AUDIO_OUTPUT_BUFFER: &'static str = "audio_output_buffer";
    pub const MIDI_INPUT: &'static str = "midi_input";
    pub const MIDI_INPUT_CHANNEL: &'static str = "midi_input_channel";
    pub const MIDI_RECORDING: &'static str = "midi_recording";
    pub const AUDITION_NOTES: &'static str = "audition_notes";
    pub const CHORDS_ENABLED: &'static str = "chords_enabled";
    pub const AUDITION_VELOCITY: &'static str = "audition_velocity";
    pub const TYPE_SIZE: &'static str = "type_size";
    pub const LEGEND: &'static str = "legend";
    pub const GLASS_COLOR: &'static str = "glass_color";
}

/// The colors of the display's light.
pub struct GlassColorWords;

impl GlassColorWords {
    pub const GREEN: &'static str = "green";
    pub const BLUE: &'static str = "blue";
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
