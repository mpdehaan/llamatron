// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The messages the tracker and the daemon speak over the daemon's standard input and output: each a MessagePack array
//! whose first item is the message's kind, framed by its length as four bytes, most significant first, so that a reader
//! always knows where one ends. Any front end that can write MessagePack can drive the daemon.
//!
//! To the daemon: `["instrument", number, spec]`, `["notes", [[seconds, kind, instrument, pitch, velocity], ...]]`,
//! `["silence"]`, `["close"]`, FluidSynth's `["soundfont", library, soundfont, gain]` (answered `soundfont_ready` or
//! `failed`), `["midi", [[seconds, status, first, second], ...]]` and `["forget_midi", seconds]`, and, offline,
//! `["render", path, seconds]`.
//! From the daemon: `["ready", rate, delay]`, `["failed", problem, detail]`, `["load", {...}]` every half second while
//! it plays, `["statistics", {...}]` as it closes, and, offline, `["rendered", {...}]`.

pub mod values;

use std::io::{self, Read, Write};

use llamatron_names::fill;
use llamatron_names::wire;
use llamatron_strings::errors;
use llamatron_strings::named;
use rmpv::Value;

/// The bytes of a message's length, before the message.
const LENGTH_BYTES: usize = 4;

pub const READY: &str = wire::READY;
pub const FAILED: &str = wire::FAILED;
pub const LOAD: &str = wire::LOAD;
pub const STATISTICS: &str = wire::STATISTICS;
pub const RENDERED: &str = wire::RENDERED;
pub const INSTRUMENT: &str = wire::INSTRUMENT;
pub const NOTES: &str = wire::NOTES;
pub const SILENCE: &str = wire::SILENCE;
pub const CLOSE: &str = wire::CLOSE;
pub const RENDER: &str = wire::RENDER;
pub const SOUNDFONT: &str = wire::SOUNDFONT;
pub const SOUNDFONT_READY: &str = wire::SOUNDFONT_READY;
pub const MIDI: &str = wire::MIDI;
pub const FORGET_MIDI: &str = wire::FORGET_MIDI;
/// The longest message the daemon reads, past which the stream is taken to be broken.
const LONGEST_MESSAGE: usize = 64 << 20;

/// Read one message, or None at the end of the stream.
pub fn read_message(input: &mut impl Read) -> io::Result<Option<Value>> {
    let mut length = [0u8; LENGTH_BYTES];
    if let Err(problem) = input.read_exact(&mut length) {
        if problem.kind() == io::ErrorKind::UnexpectedEof {
            return Ok(None);
        }
        return Err(problem);
    }
    let length = u32::from_be_bytes(length) as usize;
    if length > LONGEST_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            named(
                errors::ERR_MESSAGE_TOO_LONG,
                &[(fill::LENGTH, (length).to_string().into())],
            ),
        ));
    }
    let mut body = vec![0u8; length];
    input.read_exact(&mut body)?;
    rmpv::decode::read_value(&mut body.as_slice())
        .map(Some)
        .map_err(|problem| io::Error::new(io::ErrorKind::InvalidData, problem.to_string()))
}

/// Write one message and flush it.
pub fn write_message(output: &mut impl Write, message: &Value) -> io::Result<()> {
    let mut body = Vec::new();
    rmpv::encode::write_value(&mut body, message)?;
    output.write_all(&(body.len() as u32).to_be_bytes())?;
    output.write_all(&body)?;
    output.flush()
}

/// A message of a kind and its items.
pub fn message(kind: &str, items: Vec<Value>) -> Value {
    let mut all = vec![Value::from(kind)];
    all.extend(items);
    Value::Array(all)
}

/// A mapping of names to values, for statistics.
pub fn mapping(pairs: Vec<(&str, Value)>) -> Value {
    Value::Map(
        pairs
            .into_iter()
            .map(|(name, value)| (Value::from(name), value))
            .collect(),
    )
}

/// Where a serving loop reads its messages from: the tracker's pipe when the daemon runs as its own program, or a channel
/// when a front end runs the backend's code on threads of its own process.
pub trait Inbox {
    /// The next message, or None once the sender has gone.
    fn next_message(&mut self) -> io::Result<Option<Value>>;
}

impl Inbox for std::sync::mpsc::Receiver<Value> {
    fn next_message(&mut self) -> io::Result<Option<Value>> {
        Ok(self.recv().ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_reads_back_as_written() {
        let (at, instrument, pitch, velocity) = (1.5, 3, 60, 100);
        let sent = message(
            NOTES,
            vec![Value::Array(vec![Value::Array(vec![
                at.into(),
                0.into(),
                instrument.into(),
                pitch.into(),
                velocity.into(),
            ])])],
        );
        let mut wire = Vec::new();
        write_message(&mut wire, &sent).unwrap();
        let read = read_message(&mut wire.as_slice()).unwrap().unwrap();
        assert_eq!(read, sent);
        assert!(read_message(&mut [].as_slice()).unwrap().is_none());
    }
}
