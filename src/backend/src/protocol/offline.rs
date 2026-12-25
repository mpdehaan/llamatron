// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What playback asks of the offline renderer, which plays a WAV export's built-in and FluidSynth tracks into
//! samples: the export's seed, the instruments' sounds, the mixers, notes and MIDI timed from zero, FluidSynth, the
//! render and closing.

use std::path::PathBuf;

use llamatron_core::data::Data;
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::engine::MidiTarget;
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
    /// Play a plugin's slot through the block of the plugin's process in a folder, the process set to play offline.
    Plugin {
        slot: usize,
        block: PathBuf,
    },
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
    /// What it carries beside its pitch and velocity.
    pub details: NoteDetails,
}

/// A MIDI message for FluidSynth or a plugin, timed in seconds from zero: what plays it, its status and two data bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedMidi {
    pub seconds: f64,
    pub target: MidiTarget,
    pub status: u8,
    pub first: u8,
    pub second: u8,
}
