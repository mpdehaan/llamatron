// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine: notes scheduled at exact samples, played by the instruments' voices, mixed a span at a time and made safe.
//!
//! Everything here counts samples from the start of the stream, so that a note's place is a whole number and never
//! drifts; a note begins on its exact sample within its span, so a song's timing is as exact as the clock it was
//! scheduled by. Every span is as long as the last and starts on a whole multiple of its length (span.rs), so that the
//! sound is the same, sample for sample, whatever the length of the chunks it is asked for in. The engine is owned by the
//! audio callback (or by the offline render, which plays it the same way into a file) and allocates nothing while it
//! plays: everything it holds is made ahead, and what it lets go of is handed to the housekeeper to free, never freed in
//! the callback.

mod events;
mod fading;
mod late_endings;
mod limiter;
pub mod metering;
mod mixing;
mod plugin_effect;
pub mod plugin_slot;
pub mod recording;
pub(crate) mod safety;
mod schedule;
pub(crate) mod span;
#[cfg(test)]
mod tests;
mod voices;
pub(crate) mod workers;

use std::collections::BinaryHeap;

use fading::FadeGain;
use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::effects::plugin::shape_plugin_effects_with;
use llamatron_synthesis::synth::oscillators::speech::dictionary::read_pronouncing_dictionary;
use metering::OutputTap;
use safety::OutputGuard;
use span::{WorkedSpan, SPAN};

pub use self::events::{Bin, EngineEvent, InstrumentChange, MidiEvent, MidiTarget, Trash};
use self::plugin_effect::PluginEffectSlot;
use self::plugin_slot::{PluginSlot, MOST_PLUGINS, SHORTEST_RESERVE};
use self::recording::RecordingTap;
use crate::constants::wire;
use crate::fluid::{Fluid, FluidBlock, FLUID_CHANNELS};
use crate::input::slot::{HeardTime, InputSlot};
use crate::input::MOST_INPUTS;
use crate::instrument::patch::{Chunk, Patch};
use crate::mixers::Mixers;

/// How far after a note's start its last note's end may fall and still count as ending first, not overlapping.
const OVERLAP_TOLERANCE_SECONDS: f64 = 0.003;
/// What a value's two parts and a tempo are counted in, as the engine reckons them.
const VALUE_PART: f64 = wire::VALUE_PART as f64;
const TEMPO_TENTHS: f64 = wire::TEMPO_TENTHS as f64;
pub(crate) const MOST_INSTRUMENTS: usize = 1024;
pub(crate) const MOST_VOICES: usize = 512;
pub(crate) const MOST_EVENTS: usize = 1 << 16;

/// What the engine counts for playback's timing statistics and for an export's report.
#[derive(Clone, Copy, Default)]
pub(crate) struct Counts {
    pub(crate) late: u64,
    pub(crate) runaways: u64,
    /// How many times an instrument failed as it was worked out.
    pub(crate) failures: u64,
    pub(crate) dropped_notes: u64,
    pub(crate) voices: u64,
}

pub struct AudioEngine {
    pub(crate) rate: f64,
    instruments: Vec<Option<Box<Patch>>>,
    /// The song's submixers and master, which every built-in instrument plays into.
    mixers: Box<Mixers>,
    events: BinaryHeap<EngineEvent>,
    fluid: Option<Box<Fluid>>,
    /// The MIDI for FluidSynth and the plugins, each message with what plays it.
    midi: BinaryHeap<MidiEvent>,
    /// FluidSynth's block: each MIDI channel's pair, which plays into its submixer.
    fluid_block: FluidBlock,
    /// The plugins played, by their slots.
    plugins: Vec<Option<Box<PluginSlot>>>,
    /// The sound inputs played, by their slots, and the moment a sample is heard at, which they are read by.
    inputs: Vec<Option<Box<InputSlot>>>,
    heard: HeardTime,
    /// The gain fades set on each built-in instrument, by its number, on each FluidSynth channel, on each plugin and on
    /// each sound input.
    instrument_gains: Vec<FadeGain>,
    fluid_gains: Vec<FadeGain>,
    plugin_gains: Vec<FadeGain>,
    input_gains: Vec<FadeGain>,
    /// How many spans later than it is asked for a plugin's sound is heard live.
    plugin_reserve: usize,
    /// The song's tempo as the built-in instruments were last told it, which the plugins are told too.
    tempo: f64,
    order: u64,
    next_voice: u64,
    pub(crate) guard: OutputGuard,
    pub(crate) counts: Counts,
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
    /// What the engine renders for, a sound card or a file.
    rendering: Rendering,
    /// The play's seed, mixed into the seeds of every instrument and mixer put in place.
    play_seed: PlaySeed,
    /// The chunk being worked out, which a note taking a voice over plays its instrument up to.
    chunk: Chunk,
    /// The span worked out last, which every chunk asked for is written from.
    worked: WorkedSpan,
    /// The copy made of one output for the meter that shows it, while one does.
    tap: Option<Box<OutputTap>>,
    /// The copy made of what is recorded, while something is.
    recording: Option<Box<RecordingTap>>,
}

/// What an engine renders for: a sound card, in time, its instruments shared among the helper threads by how heavy the
/// work is and its lists of events never growing; or a file, as fast as it can, its instruments always shared and its
/// lists of events as long as the song needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rendering {
    Live,
    Offline,
}

impl Rendering {
    /// Whether a list of events holding some already takes another.
    fn has_room_after(self, events: usize) -> bool {
        self == Rendering::Offline || events < MOST_EVENTS
    }
}

/// The share of a block's time past which its instruments are shared among the helper threads, how long the work must
/// stay lighter before they are not, in seconds, and the fewest busy instruments worth sharing.
const SHARED_FROM_SHARE: f64 = 0.25;
const SHARED_FOR_SECONDS: f64 = 1.0;
const FEWEST_SHARED: usize = 2;

impl AudioEngine {
    /// The engine, made where the program starts playing or exporting, away from the audio thread: the static data
    /// the instruments read (Speech's pronouncing dictionary) is read here, never when a line is first said, and every
    /// plugin effect compiled from now on crosses to its process through its block.
    pub fn new(rate: f64, bin: Bin) -> AudioEngine {
        read_pronouncing_dictionary();
        shape_plugin_effects_with(PluginEffectSlot::opened);
        AudioEngine {
            rate,
            instruments: (0..MOST_INSTRUMENTS).map(|_| None).collect(),
            mixers: Box::new(Mixers::plain(rate)),
            events: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid: None,
            midi: BinaryHeap::with_capacity(MOST_EVENTS),
            fluid_block: FluidBlock::new(llamatron_synthesis::dsp::MOST_FRAMES),
            plugins: (0..MOST_PLUGINS).map(|_| None).collect(),
            inputs: (0..MOST_INPUTS).map(|_| None).collect(),
            heard: HeardTime::default(),
            instrument_gains: (0..MOST_INSTRUMENTS).map(|_| FadeGain::new(rate)).collect(),
            fluid_gains: (0..FLUID_CHANNELS).map(|_| FadeGain::new(rate)).collect(),
            plugin_gains: (0..MOST_PLUGINS).map(|_| FadeGain::new(rate)).collect(),
            input_gains: (0..MOST_INPUTS).map(|_| FadeGain::new(rate)).collect(),
            plugin_reserve: SHORTEST_RESERVE,
            tempo: llamatron_synthesis::dsp::FIRST_TEMPO,
            order: 0,
            next_voice: 0,
            guard: OutputGuard::new(rate),
            counts: Counts::default(),
            bin,
            workers: workers::Workers::new(MOST_INSTRUMENTS),
            handed: Vec::with_capacity(MOST_INSTRUMENTS),
            shares: true,
            light_seconds: 0.0,
            rendering: Rendering::Live,
            play_seed: PlaySeed::default(),
            chunk: Chunk::default(),
            worked: WorkedSpan::new(SPAN),
            tap: None,
            recording: None,
        }
    }

    /// Work sound out in spans of another length from now on, for a test of what a span's edge changes, one sample long
    /// having no edge to hear, or for a tool timing one.
    #[cfg(feature = "testing")]
    pub fn set_span(&mut self, frames: usize) {
        self.worked = WorkedSpan::new(frames);
    }

    /// An engine for a render to a file; the mix is the same as a live engine's, the instruments mixed in their order.
    pub(crate) fn offline(rate: f64) -> AudioEngine {
        AudioEngine { rendering: Rendering::Offline, ..AudioEngine::new(rate, None) }
    }

    fn throw_away(&mut self, trash: Trash) {
        if let Some(bin) = &mut self.bin {
            // A full bin frees here, which only a flood of edits could cause.
            let _ = bin.push(trash);
        }
    }

    /// Let go of a drum's hit, where there is one, off the audio thread.
    fn throw_away_hit(&mut self, hit: Option<HitSamples>) {
        if let Some(hit) = hit {
            self.throw_away(Trash::Hit(hit));
        }
    }
}
