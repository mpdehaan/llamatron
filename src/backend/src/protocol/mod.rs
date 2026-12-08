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

use std::io::{self};

use rmpv::Value;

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
