// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tracker asks of the offline renderer, which plays a WAV export's built-in and FluidSynth tracks into a
//! file: the instruments' sounds, the mixers, notes and MIDI timed from zero, FluidSynth, the render and closing.

use llamatron_core::data::Data;

use crate::protocol::FluidSettings;

/// One request the tracker hands the offline renderer.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderRequest {
    Instrument {
        number: usize,
        sound: Data,
    },
    Mixers(Data),
    Notes(Vec<ScheduledNote>),
    SoundFont(FluidSettings),
    Midi(Vec<ScheduledMidi>),
    /// Render everything scheduled into a WAV file at a path, for a number of seconds.
    Render {
        path: String,
        seconds: f64,
    },
    Close,
}

/// A note for the built-in engine, timed in seconds from zero: its kind (`wire::event`), instrument, pitch and velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScheduledNote {
    pub seconds: f64,
    pub kind: i64,
    pub instrument: usize,
    pub pitch: f64,
    pub velocity: f64,
}

/// A MIDI message for FluidSynth, timed in seconds from zero: its status and two data bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScheduledMidi {
    pub seconds: f64,
    pub status: u8,
    pub first: u8,
    pub second: u8,
}
