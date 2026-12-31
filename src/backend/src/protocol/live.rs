// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What playback asks of the live loop, the real-time sender: opening on its ports, the events to send, taking
//! events back, silencing, a play's seed, the built-in instruments' sounds and the song's mixers, and closing.

use std::path::PathBuf;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::mixers::MixerPlace;

use crate::audio::output_buffer::OutputBuffer;
use crate::constants::audio::STEREO;
use crate::constants::wire::INSTRUMENTS_PER_PORT;
use crate::engine::recording::{RecordedSource, Recording};
use crate::mixers::balance;
use crate::protocol::FluidSetup;
use crate::sender::engine::TimedEvent;

/// One request playback hands the live loop; the first is always `Open`.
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
    /// Everything stopped but the notes of the tags kept, a MIDI keyboard's keys that are down.
    StopAll {
        kept: Vec<u32>,
    },
    /// Note offs, all notes off and all sound off on each port's place and channel.
    Silence(Vec<(usize, u8)>),
    /// The seed of a new play's sound, for the sounds and mixers sent after it and the drums' hits.
    PlaySeed(PlaySeed),
    Sounds(Vec<PortSound>),
    Mixers(Data),
    /// Tell the spectrum of a sound, in place of the one told before; or of none.
    Meter(Option<MeteredSound>),
    /// Play a plugin's slot through the block of the plugin's process in a folder, or play nothing in it.
    Plugin {
        slot: usize,
        block: Option<PathBuf>,
    },
    /// Play a sound input in a slot, in place of the one there, or play nothing in it.
    Input {
        slot: usize,
        input: Option<PlayedInput>,
    },
    /// Record a source from a moment on the timeline on, in place of what is recorded; or nothing.
    Record(Option<RecordingSetup>),
    Close,
}

/// A recording asked for: what it is of, the moment on the timeline it starts at, in seconds, and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordingSetup {
    pub source: RecordedSource,
    pub start: f64,
    pub recording: Recording,
}

/// A sound input to play: its device, the first of the device's inputs that is heard, counted from 0, how many are, one
/// heard on both sides alike, the level it is turned to, 1 leaving it as it is, and its pan, from 0, the left, to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayedInput {
    pub device: PlayedDevice,
    pub first: usize,
    pub count: usize,
    pub level: f64,
    pub pan: f64,
}

impl PlayedInput {
    /// The level of the left and of the right.
    pub(crate) fn sides(&self) -> [f32; STEREO] {
        let (left, right) = balance(self.pan);
        [left, right].map(|side| side * self.level as f32)
    }

    /// What a stream is opened on: the device, by the system's id of it, and the inputs that are heard.
    pub(crate) fn source(&self) -> (&str, usize, usize) {
        (&self.device.id, self.first, self.count)
    }
}

/// A sound that is metered: what a channel plays, by its port's place among the opened ports and its number from 0, or
/// what one of the song's mixers sends out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeteredSound {
    Channel { port: usize, channel: usize },
    Mixer(MixerPlace),
}

/// What the sender opens on: its ports, how it hands MIDI to its ports, where its sound goes, in chunks of what size, and
/// FluidSynth where a port plays through it.
#[derive(Clone, Debug, PartialEq)]
pub struct SenderSetup {
    pub ports: Vec<OpenedPort>,
    pub driver: SendTiming,
    pub output: SoundOutput,
    pub buffer: Arc<OutputBuffer>,
    pub fluid: Option<FluidSetup>,
}

/// Where the sender's sound goes: a sound output device; or nowhere, the stream played on a clock of its own and its
/// MIDI and FluidSynth ports only recording, as tests and tools play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoundOutput {
    Device(PlayedOutput),
    Silent,
}

/// A sound output device, the computer's default where none is given; and the pair of its outputs that plays, counted
/// from 0, such as 1 for its outputs 3 and 4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayedOutput {
    pub device: Option<PlayedDevice>,
    pub pair: usize,
}

/// A sound device to open: the system's id of it, which no other device has, and the name a message gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayedDevice {
    pub id: String,
    pub name: String,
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

/// What a port plays through: a MIDI output, a group of sixteen built-in instruments, sixteen of FluidSynth's channels,
/// the plugin in a slot, or the sound input in one, which is sent the gain of its track's fades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortKind {
    Midi,
    BuiltIn { group: usize },
    FluidSynth { port: usize },
    Plugin { slot: usize },
    Input { slot: usize },
}

impl OpenedPort {
    /// The number of a built-in port's first instrument, or None for a port of another kind.
    pub(crate) fn first_instrument(&self) -> Option<usize> {
        match self.kind {
            PortKind::BuiltIn { group } => Some(group * INSTRUMENTS_PER_PORT),
            PortKind::Midi
            | PortKind::FluidSynth { .. }
            | PortKind::Plugin { .. }
            | PortKind::Input { .. } => None,
        }
    }
}

/// A built-in instrument's sound: its port's place among the opened ports, its channel and its sound's settings; none
/// where the song no longer plays it, so that it ends.
#[derive(Clone, Debug, PartialEq)]
pub struct PortSound {
    pub port: usize,
    pub channel: usize,
    pub sound: Option<Data>,
}
