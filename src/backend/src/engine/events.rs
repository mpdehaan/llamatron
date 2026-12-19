// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the engine is sent: notes and the other events of a built-in instrument, MIDI for the sampler, and what it lets go of, each ordered by its sample.

use std::cmp::Ordering;

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::oscillators::speech::SaidLine;

use crate::constants::wire::event::NOTE_OFF;
use crate::fluid::Fluid;
use crate::instrument::patch::Patch;
use crate::mixers::Mixers;

/// What the engine lets go of, for the housekeeper to free off the audio thread; nothing reads it, it is only dropped.
pub enum Trash {
    Hit(HitSamples),
    Patch(Box<Patch>),
    Fluid(Box<Fluid>),
    Mixers(Box<Mixers>),
}

/// A MIDI message for FluidSynth at its sample.
pub struct FluidMidiEvent {
    pub(crate) sample: i64,
    pub(crate) order: u64,
    pub(crate) status: u8,
    pub(crate) first: u8,
    pub(crate) second: u8,
}

impl PartialEq for FluidMidiEvent {
    fn eq(&self, other: &Self) -> bool {
        (self.sample, self.order) == (other.sample, other.order)
    }
}

impl Eq for FluidMidiEvent {}

impl PartialOrd for FluidMidiEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FluidMidiEvent {
    // Reversed, so that the heap's top is the earliest message, those of one sample in the order they came.
    fn cmp(&self, other: &Self) -> Ordering {
        (other.sample, other.order).cmp(&(self.sample, self.order))
    }
}

/// Where the engine puts what it lets go of: the housekeeper's queue, or nowhere (offline, where freeing is harmless).
pub type Bin = Option<rtrb::Producer<Trash>>;

/// One event at its sample.
pub struct EngineEvent {
    pub sample: i64,
    pub order: u64,
    pub kind: i64,
    pub instrument: usize,
    pub pitch: f64,
    pub velocity: f64,
    pub hit: Option<HitSamples>,
    /// The line of Words a bar line starts, which only a speech synth says, its note's pitch the one the line starts
    /// at; None for every other note and every event that is not a note's start.
    pub words_line: Option<SaidLine>,
}

impl EngineEvent {
    /// A note's end comes before a note's start on one sample, then the order they arrived in.
    fn key(&self) -> (i64, bool, u64) {
        (self.sample, self.kind != NOTE_OFF, self.order)
    }
}

impl PartialEq for EngineEvent {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for EngineEvent {}

impl PartialOrd for EngineEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for EngineEvent {
    // Reversed, so that the heap's top is the earliest event.
    fn cmp(&self, other: &Self) -> Ordering {
        other.key().cmp(&self.key())
    }
}
