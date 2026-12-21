// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A voice of parts: the oscillator, the envelopes, the filter, the low-pass gates, the amp, the modulators and
//! the Mod Matrix an instrument's notes play through.

use llamatron_synthesis::dsp::Random;
use llamatron_synthesis::effects::knobs::KnobModulation;
use llamatron_synthesis::synth::amp::{AmpLevel, AmpState, CompiledAmp};
use llamatron_synthesis::synth::envelopes::{CompiledEnvelope, EnvelopeMemory, ENVELOPE_COUNT};
use llamatron_synthesis::synth::filters::{CompiledFilter, FilterModulation, FilterState};
use llamatron_synthesis::synth::low_pass_gate::CompiledGate;
use llamatron_synthesis::synth::matrix::ModMatrix;
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::oscillators::CompiledOscillators;

use crate::instrument::patch::voice::GATE_COUNT;

/// A voice of parts.
pub(crate) struct PartsVoice {
    pub(super) oscillator: CompiledOscillators,
    pub(super) envelopes: [CompiledEnvelope; ENVELOPE_COUNT],
    pub(super) memory: [EnvelopeMemory; ENVELOPE_COUNT],
    pub(super) filter: Option<CompiledFilter>,
    /// A low-pass gate in the Filter's place, followed by the Amp, and one in the Amp's place, the voice's last stage.
    pub(super) gates: [Option<CompiledGate>; GATE_COUNT],
    /// What each gate's own cell remembers of the notes before, as the envelopes' memories do.
    pub(super) gate_memory: [EnvelopeMemory; GATE_COUNT],
    /// The Amp the voice ends in, which Env 1 opens (amp.rs), unless a low-pass gate stands in its place.
    pub(super) amp: CompiledAmp,
    /// Whether the Amp acts once on everything the notes summed, after the shared filter, as a kit's does, each note
    /// then only scaled by its level; and the Amp's memory on each side there.
    pub(super) amp_on_whole: bool,
    pub(super) whole_amp: AmpState,
    pub(super) right_whole_amp: AmpState,
    pub(super) own_filter: bool,
    pub(super) shared: FilterState,
    pub(super) shared_octaves: Vec<f64>,
    pub(super) shared_resonance: Vec<f64>,
    pub(super) last_octaves: f64,
    pub(super) last_resonance: f64,
    /// How far the newest note's pitch modulation moved it at the end of its last span, in semitones, which bends a
    /// shared source through the next.
    pub(super) newest_bend: f64,
    pub(super) matrix: ModMatrix,
    /// Whether Env 2 sweeps the cutoff through the Env amount, as it does unless To Filter is off.
    pub(super) env2_to_filter: bool,
    /// Whether Env 1 opens the Amp, as it does unless To Amp is off or Env 1 is none; else the note's gate opens it, its
    /// edges rounded.
    pub(super) env1_to_amp: bool,
    pub(super) reads_env2: bool,
    pub(super) matrix_reads_env2: bool,
    /// The Snail outputs the matrix reads, by slot and place, which each voice copies a sample at a time.
    pub(super) snail_reads: Vec<(usize, usize)>,
    /// What the newest note's routes moved each Snail's weightings by at the end of its last chunk, which the Snails
    /// take for the chunk ahead, a Snail belonging to the whole instrument.
    pub(super) noted_weights: [[f64; WEIGHTED_COUNT]; LFO_COUNT],
    /// What the newest note's routes moved each effect block's knobs by at the end of its last chunk.
    pub(super) noted_knobs: KnobModulation,
    /// The oscillators' own tuning in cents, an engine of one oscillator's Detune and Fine together.
    pub(super) tuning_cents: f64,
    pub(super) reads_env3: bool,
    pub(super) last_pitch: Option<f64>,
    pub(super) newest: u64,
    pub(super) random: Random,
}

impl PartsVoice {
    /// Go on from the memory of the parts an edit replaces: the random numbers the next notes draw; which note is the
    /// newest, with how far its pitch
    /// modulation bent a shared source and what its routes last moved the Snails and the effects by; the shared filter,
    /// its movement and the whole sound's Amp where they stood; each envelope's and gate's memory of the notes before,
    /// where its part is of the same kind; and the shared source's clock.
    pub(super) fn carry(&mut self, from: &PartsVoice) {
        self.random = from.random.clone();
        self.newest = from.newest;
        self.newest_bend = from.newest_bend;
        self.last_pitch = from.last_pitch;
        self.noted_weights = from.noted_weights;
        self.noted_knobs = from.noted_knobs;
        self.shared = from.shared;
        self.last_octaves = from.last_octaves;
        self.last_resonance = from.last_resonance;
        self.whole_amp = from.whole_amp;
        self.right_whole_amp = from.right_whole_amp;
        for place in 0..ENVELOPE_COUNT {
            let (part, was) = (&self.envelopes[place], &from.envelopes[place]);
            if std::mem::discriminant(part) == std::mem::discriminant(was) {
                self.memory[place] = from.memory[place];
            }
        }
        for place in 0..GATE_COUNT {
            if self.gates[place].is_some() && from.gates[place].is_some() {
                self.gate_memory[place] = from.gate_memory[place];
            }
        }
        self.oscillator.carry_source(&from.oscillator);
    }

    /// Filter a chunk that every note was summed into, where the notes share one filter.
    pub(super) fn filter_shared(&self, state: &mut FilterState, buffer: &mut [f32]) {
        let (Some(filter), false) = (&self.filter, self.own_filter) else {
            return;
        };
        for (place, sample) in buffer.iter_mut().enumerate() {
            let moves = FilterModulation {
                octaves: self.shared_octaves[place],
                resonance: self.shared_resonance[place],
            };
            let out = filter.process(state, *sample as f64, moves);
            *sample = out as f32;
        }
    }

    /// A note through its Amp: on a kit, scaled only by its opening, the Amp's own sound acting on the whole kit.
    #[inline]
    pub(super) fn voice_amp(&self, state: &mut AmpState, wave: f64, opening: AmpLevel) -> f64 {
        if self.amp_on_whole {
            return wave * opening.level * opening.moved;
        }
        self.amp.process(state, wave, opening)
    }

    /// A chunk every note was summed into through the Amp, where the Amp acts on the whole sound, fully open.
    pub(super) fn amp_whole(&self, state: &mut AmpState, buffer: &mut [f32]) {
        if !self.amp_on_whole {
            return;
        }
        let open = AmpLevel { level: 1.0, moved: 1.0 };
        for sample in buffer.iter_mut() {
            *sample = self.amp.process(state, f64::from(*sample), open) as f32;
        }
    }

    /// Whether a note rings past its end, by an envelope of its oscillator's own that nothing else closes.
    pub(super) fn rings_out(&self) -> bool {
        self.oscillator.rings_out() && !self.env1_to_amp
    }
}
