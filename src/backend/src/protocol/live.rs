// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tracker asks of the live loop, the real-time sender: opening on its ports, the events to send, taking
//! events back, silencing, the built-in instruments' sounds and the song's mixers, and closing.

use llamatron_core::data::Data;

use crate::constants::wire::INSTRUMENTS_PER_PORT;
use crate::protocol::FluidSetup;
use crate::sender::engine::TimedEvent;

/// One request the tracker hands the live loop; the first is always `Open`.
#[derive(Clone, Debug, PartialEq)]
pub enum LiveRequest {
    Open(SenderSetup),
    /// Take this moment as the timeline's zero.
    Start,
    Add(Vec<TimedEvent>),
    /// Take back a play's events due after a moment on the timeline.
    Forget {
        tag: u32,
        after: f64,
    },
    StopTag(u32),
    StopAll,
    /// Note offs, all notes off and all sound off on each port's place and channel.
    Silence(Vec<(usize, u8)>),
    Sounds(Vec<PortSound>),
    Mixers(Data),
    Close,
}

/// What the sender opens on: its ports, whether it only records what it would send, how it hands MIDI to its ports,
/// the sound output by name (none for the computer's default), and FluidSynth where a port plays through it.
#[derive(Clone, Debug, PartialEq)]
pub struct SenderSetup {
    pub ports: Vec<OpenedPort>,
    pub recording: bool,
    pub driver: SendTiming,
    pub device: Option<String>,
    pub fluid: Option<FluidSetup>,
}

/// How the sender hands MIDI to its ports: each event stamped with its time ahead of it, or sent at its moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendTiming {
    Timestamped,
    Immediate,
}

/// A port the sender opens: its name and what it plays through.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenedPort {
    pub name: String,
    pub kind: PortKind,
}

/// What a port plays through: a MIDI output, a group of sixteen built-in instruments, or FluidSynth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortKind {
    Midi,
    BuiltIn { group: usize },
    FluidSynth,
}

impl OpenedPort {
    /// The number of a built-in port's first instrument, or None for a port of another kind.
    pub(crate) fn first_instrument(&self) -> Option<usize> {
        match self.kind {
            PortKind::BuiltIn { group } => Some(group * INSTRUMENTS_PER_PORT),
            PortKind::Midi | PortKind::FluidSynth => None,
        }
    }
}

/// A built-in instrument's sound: its port's place among the opened ports, its channel and its sound's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct PortSound {
    pub port: usize,
    pub channel: usize,
    pub sound: Data,
}
