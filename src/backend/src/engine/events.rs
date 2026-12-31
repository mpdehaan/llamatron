// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the engine is sent, notes and the other events of a built-in instrument and MIDI for the sampler, each ordered by
//! its sample and its place among those of one sample; and what it lets go of.

use std::cmp::Ordering;

use llamatron_midi::{CHANNEL_MASK, KIND_MASK};
use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::note_details::NoteDetails;

use super::metering::OutputTap;
use super::plugin_slot::PluginSlot;
use super::recording::RecordingTap;
use crate::fluid::Fluid;
use crate::input::slot::InputSlot;
use crate::instant_place::InstantPlace;
use crate::instrument::patch::Patch;
use crate::mixers::Mixers;

/// A numbered instrument given a sound from now on, or ended, with no sound, where the song no longer plays it.
pub struct InstrumentChange {
    pub(crate) number: usize,
    pub(crate) patch: Option<Box<Patch>>,
}

/// What the engine lets go of, for the housekeeper to free off the audio thread; nothing reads it, it is only dropped.
pub enum Trash {
    Hit(HitSamples),
    Patch(Box<Patch>),
    InstrumentChanges(Vec<InstrumentChange>),
    Fluid(Box<Fluid>),
    Mixers(Box<Mixers>),
    Tap(Box<OutputTap>),
    Plugin(Box<PluginSlot>),
    Input(Box<InputSlot>),
    Recording(Box<RecordingTap>),
}

/// What plays a MIDI message the engine is sent: FluidSynth through one of its ports, the plugin in a slot, or the sound
/// input in one, which takes a fade's gain alone; each port and slot counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiTarget {
    FluidSynth(usize),
    Plugin(usize),
    Input(usize),
}

/// A MIDI message for FluidSynth, a plugin or a sound input at its sample.
pub struct MidiEvent {
    pub(crate) sample: i64,
    pub(crate) order: u64,
    pub(crate) target: MidiTarget,
    pub(crate) status: u8,
    pub(crate) first: u8,
    pub(crate) second: u8,
}

impl MidiEvent {
    /// Which of its port's sixteen channels it is for, counted from 0.
    pub(crate) fn channel(&self) -> usize {
        usize::from(self.status & CHANNEL_MASK)
    }

    /// What it is ordered by: its sample, its place among those of one sample, then the order they came in.
    fn key(&self) -> (i64, InstantPlace, u64) {
        (self.sample, InstantPlace::from_midi(self.status & KIND_MASK, self.first), self.order)
    }
}

impl PartialEq for MidiEvent {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for MidiEvent {}

impl PartialOrd for MidiEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MidiEvent {
    // Reversed, so that the heap's top is the earliest message.
    fn cmp(&self, other: &Self) -> Ordering {
        other.key().cmp(&self.key())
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
    /// How many samples before its sample the hand that plays a note lands on its string, of which the engine tells
    /// the instrument first: none once it has, and for every event with no such hand.
    pub lands_before: u32,
    /// What a note carries beside its pitch and velocity, the pitch of one that says a line of Words the one the line
    /// starts at; nothing for an event that is no note's.
    pub details: NoteDetails,
}

impl EngineEvent {
    /// The sample the engine takes it at: its own, or the one its hand lands at while the instrument is still to be told
    /// of that.
    pub(crate) fn due(&self) -> i64 {
        self.sample - i64::from(self.lands_before)
    }

    /// What it is ordered by: the sample it is due at, its place among those of one sample, then the order they came in.
    fn key(&self) -> (i64, InstantPlace, u64) {
        (self.due(), InstantPlace::from_engine_kind(self.kind), self.order)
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
