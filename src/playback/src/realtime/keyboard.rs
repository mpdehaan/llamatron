// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's MIDI inputs as playback offers them, by their names, none listed and none opened while the sound is
//! silent, so that no test depends on the computer; and the keys an input opened presses and lets go.

use std::sync::mpsc::Sender;

pub use llamatron_backend::key_message::{KeyMessage, KeyMotion};
use llamatron_backend::midi_input::{input_names, MidiInputReader};
use llamatron_backend::protocol::live::SoundOutput;

use crate::realtime::backend::sound_output;

/// The computer's MIDI inputs by their names; none while the sound is silent.
pub fn input_port_names() -> Vec<String> {
    match sound_output() {
        SoundOutput::Device(_) => input_names(),
        SoundOutput::Silent => Vec::new(),
    }
}

/// A MIDI input opened, its keys sent on as they arrive, until it is dropped.
pub struct KeyboardInput {
    name: String,
    _reader: Option<MidiInputReader>,
}

impl KeyboardInput {
    /// The input of a name opened, each key pressed or let go on it sent to `keys`; while the sound is silent, or where
    /// the computer has no such input or it cannot be opened, it is noted as asked for and reads nothing, so that it is
    /// not asked for again until another is chosen.
    pub fn open(name: &str, keys: Sender<KeyMessage>) -> KeyboardInput {
        let reader = match sound_output() {
            // An input that cannot be opened reads as not connected where its field shows it.
            SoundOutput::Device(_) => MidiInputReader::open(name, keys).ok(),
            SoundOutput::Silent => None,
        };
        KeyboardInput { name: name.to_string(), _reader: reader }
    }

    /// The input's name, as it was asked for.
    pub fn name(&self) -> &str {
        &self.name
    }
}
