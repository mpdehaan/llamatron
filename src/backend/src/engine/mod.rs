// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine: notes scheduled at exact samples, played by the instruments' voices, mixed a chunk at a time and made safe.
//!
//! Everything here counts samples from the start of the stream, so that a note's place is a whole number and never
//! drifts; a note begins on its exact sample within its chunk, so a song's timing is as exact as the clock it was
//! scheduled by, whatever the chunk size. The engine is owned by the audio callback (or by the offline render, which plays
//! it the same way into a file) and allocates nothing while it plays: everything it holds is made ahead, and what it lets
//! go of is handed to the housekeeper to free, never freed in the callback.

mod events;
mod mixing;
pub mod safety;
mod schedule;
#[cfg(test)]
mod tests;
mod voices;
pub mod workers;

use std::collections::BinaryHeap;

#[cfg(test)]
use llamatron_names::spec;
use safety::OutputGuard;

pub use self::events::{Bin, Event, MidiEvent, Trash};
use crate::fluid::Fluid;
use crate::instrument::patch::{Patch, Voice, Worked};

/// The channels FluidSynth renders into, left and right, interleaved; and a velocity's top, by which a note's velocity
/// becomes a share.
const STEREO: usize = 2;
const VELOCITY_TOP: f64 = 127.0;

/// The most frames a chunk of audio holds, which every buffer that a chunk fills is made for.
pub const MOST_FRAMES: usize = 8192;
/// The tempo a song is taken to play at until it says, in quarter notes a minute, and a minute's seconds, which turn a
/// tempo into a beat's length.
pub const FIRST_TEMPO: f64 = 120.0;
pub const SECONDS_A_MINUTE: f64 = 60.0;

pub const NOTE_ON: i64 = 0;
pub const NOTE_OFF: i64 = 1;
/// How far after a note's start its last note's end may fall and still count as ending first, not overlapping.
const OVERLAP_TOLERANCE_SECONDS: f64 = 0.003;
pub const ALL_OFF: i64 = 2;
pub const FORGET: i64 = 3;
pub const SCENE_STARTED: i64 = 4;
/// A MIDI CC for an instrument: its number in the pitch's place, its value, 0 to 127, in the velocity's.
pub const CONTROL: i64 = 5;
/// The song's tempo for an instrument's LFOs that follow it, sent in two parts as two MIDI values can carry it: its tenths
/// of a quarter note a minute, the coarse part (the tenths over 128) first, then the fine (the rest), each in the
/// velocity's place.
pub const TEMPO_COARSE: i64 = 6;
pub const TEMPO_FINE: i64 = 7;
/// Playback of an instrument starting from silence, and stopping: its LFOs run only between, and On play ones start
/// from zero.
pub const PLAY_STARTED: i64 = 8;
pub const PLAY_STOPPED: i64 = 9;
/// What a tempo's two parts are counted in: 128 fine steps to a coarse one, and tenths of a quarter note a minute.
const TEMPO_PART: f64 = 128.0;
const TEMPO_TENTHS: f64 = 10.0;
pub const MOST_INSTRUMENTS: usize = 1024;
pub const MOST_VOICES: usize = 512;
pub const MOST_EVENTS: usize = 1 << 16;

/// What the engine counts for the tracker's timing statistics.
#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub late: u64,
    pub runaways: u64,
    pub dropped_notes: u64,
    pub voices: u64,
}

pub struct Engine {
    pub rate: f64,
    instruments: Vec<Option<Box<Patch>>>,
    events: BinaryHeap<Event>,
    fluid: Option<Box<Fluid>>,
    midi: BinaryHeap<MidiEvent>,
    fluid_scratch: Vec<f32>,
    pub right_guard: OutputGuard,
    order: u64,
    next_voice: u64,
    pub guard: OutputGuard,
    pub counts: Counts,
    bin: Bin,
    /// The helper threads a block's busy instruments are shared among, and where on their board each was put.
    workers: workers::Workers,
    handed: Vec<usize>,
    /// Whether the block's instruments are shared among the helpers. It starts on, comes on with any block whose
    /// instruments, their work added up as one thread would do it, took past SHARED_FROM_SHARE of its time, and goes
    /// off only after a whole second of lighter blocks, so that a quiet block between notes never leaves the next,
    /// heavy one on a single thread; their own work is added rather than the block's time, which sharing shortens.
    shares: bool,
    /// How long the work has stayed lighter, in seconds.
    light_seconds: f64,
}

/// The share of a block's time past which its instruments are shared among the helper threads, how long the work must
/// stay lighter before they are not, in seconds, and the fewest busy instruments worth sharing.
const SHARED_FROM_SHARE: f64 = 0.25;
const SHARED_FOR_SECONDS: f64 = 1.0;
const FEWEST_SHARED: usize = 2;

impl Engine {
    pub fn new(rate: f64, bin: Bin) -> Engine {
        Engine {
            rate,
            instruments: (0..MOST_INSTRUMENTS).map(|_| None).collect(),
            events: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid: None,
            midi: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid_scratch: vec![0.0; STEREO * MOST_FRAMES],
            right_guard: OutputGuard::new(rate),
            order: 0,
            next_voice: 0,
            guard: OutputGuard::new(rate),
            counts: Counts::default(),
            bin,
            workers: workers::Workers::new(MOST_INSTRUMENTS),
            handed: Vec::with_capacity(MOST_INSTRUMENTS),
            shares: true,
            light_seconds: 0.0,
        }
    }

    fn throw_away(&mut self, trash: Trash) {
        if let Some(bin) = &mut self.bin {
            // A full bin frees here, which only a flood of edits could cause.
            let _ = bin.push(trash);
        }
    }
}
