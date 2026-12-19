// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's MIDI inputs: their names, and one opened, each key pressed or let go on it handed through a channel
//! as it arrives, with no lock taken while reading.

use std::sync::mpsc::Sender;

use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use midir::{Ignore, MidiInput, MidiInputConnection};

use crate::constants::wire;
use crate::key_message::KeyMessage;
use crate::protocol::answers::{BackendError, BackendErrorKind};

/// Every MIDI input's name, as the computer lists them; none where the computer's MIDI cannot be reached.
pub fn input_names() -> Vec<String> {
    let Ok(input) = MidiInput::new(wire::LLAMATRON) else {
        return Vec::new();
    };
    input.ports().iter().filter_map(|port| input.port_name(port).ok()).collect()
}

/// A MIDI input opened, reading until it is dropped.
pub struct MidiInputReader {
    _connection: MidiInputConnection<()>,
}

impl MidiInputReader {
    /// Open the input of a name, each key pressed or let go on it sent to `keys`; refused where the computer has no
    /// input of that name or it cannot be opened.
    pub fn open(name: &str, keys: Sender<KeyMessage>) -> Result<MidiInputReader, BackendError> {
        let mut input = MidiInput::new(wire::LLAMATRON).map_err(|problem| failure(&problem))?;
        input.ignore(Ignore::All);
        let port = input
            .ports()
            .into_iter()
            .find(|port| input.port_name(port).is_ok_and(|found| found == name))
            .ok_or_else(|| {
                failure(&named(errors::ERR_NO_SUCH_MIDI_INPUT, &[(fill::NAME, name.into())]))
            })?;
        let read = move |_: u64, bytes: &[u8], (): &mut ()| {
            if let Some(key) = KeyMessage::from_bytes(bytes) {
                // The reader gone, the input is closing and nothing waits for the key.
                let _ = keys.send(key);
            }
        };
        let connection =
            input.connect(&port, wire::LLAMATRON, read, ()).map_err(|problem| failure(&problem))?;
        Ok(MidiInputReader { _connection: connection })
    }
}

fn failure(problem: &impl ToString) -> BackendError {
    BackendError { kind: BackendErrorKind::Port, reason: problem.to_string() }
}
