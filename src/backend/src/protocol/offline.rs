// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What playback asks of the offline renderer, which plays a WAV export's built-in and FluidSynth tracks into
//! samples: the export's seed, the instruments' sounds, the mixers, notes and MIDI timed from zero, FluidSynth, the
//! render and closing.

use llamatron_core::data::Data;
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::synth::oscillators::speech::SaidLine;

use crate::protocol::FluidSetup;

/// One request playback hands the offline renderer.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderRequest {
    /// The seed of the export's sound, for the instruments, mixers and drums' hits sent after it.
    PlaySeed(PlaySeed),
    Instrument {
        number: usize,
        sound: Data,
    },
    Mixers(Data),
    Notes(Vec<ScheduledNote>),
    SoundFont(FluidSetup),
    Midi(Vec<TimedMidi>),
    /// Render everything scheduled for a number of seconds, the samples handed back.
    Render {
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
    /// The line of Words a bar line starts, which only a speech synth says, on the note that says it.
    pub words_line: Option<SaidLine>,
}

/// A MIDI message for FluidSynth, timed in seconds from zero: its status and two data bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedMidi {
    pub seconds: f64,
    pub status: u8,
    pub first: u8,
    pub second: u8,
}
