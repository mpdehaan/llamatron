// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A voice of parts: the oscillator, the envelopes, the filter, the low-pass gates, the amp, the modulators and
//! the Mod Matrix an instrument's notes play through.

use crate::dsp::Random;
use crate::instrument::patch::voice::GATE_COUNT;
use crate::parts::effects::knobs::KnobMoves;
use crate::parts::synth::amp::AmpPart;
use crate::parts::synth::envelopes::{EnvelopeMemory, EnvelopePart, ENVELOPE_COUNT};
use crate::parts::synth::filters::{FilterMoves, FilterPart, FilterState};
use crate::parts::synth::low_pass_gate::GatePart;
use crate::parts::synth::matrix::ModMatrix;
use crate::parts::synth::modulators::snail::WEIGHTED_COUNT;
use crate::parts::synth::modulators::LFO_COUNT;
use crate::parts::synth::oscillators::OscillatorPart;

/// A voice of parts.
pub struct Modular {
    pub(super) oscillator: OscillatorPart,
    pub(super) envelopes: [EnvelopePart; ENVELOPE_COUNT],
    pub(super) memory: [EnvelopeMemory; ENVELOPE_COUNT],
    pub(super) filter: Option<FilterPart>,
    /// A low-pass gate in the Filter's place, followed by the Amp, and one in the Amp's place, the voice's last stage.
    pub(super) gates: [Option<GatePart>; GATE_COUNT],
    /// What each gate's own cell remembers of the notes before, as the envelopes' memories do.
    pub(super) gate_memory: [EnvelopeMemory; GATE_COUNT],
    /// The Amp the voice ends in, which Env 1 opens (amp.rs), unless a low-pass gate stands in its place.
    pub(super) amp: AmpPart,
    pub(super) own_filter: bool,
    pub(super) shared: FilterState,
    pub(super) shared_octaves: Vec<f64>,
    pub(super) shared_resonance: Vec<f64>,
    pub(super) last_octaves: f64,
    pub(super) last_resonance: f64,
    pub(super) matrix: ModMatrix,
    /// Whether Env 2 sweeps the cutoff through the Env amount, as it does unless To Filter is off.
    pub(super) env2_to_filter: bool,
    /// Whether Env 1 opens the Amp, as it does unless To Amp is off; off, the note's gate opens it, its edges rounded.
    pub(super) env1_to_amp: bool,
    pub(super) reads_env2: bool,
    pub(super) matrix_reads_env2: bool,
    /// The Snail outputs the matrix reads, by slot and place, which each voice copies a sample at a time.
    pub(super) snail_reads: Vec<(usize, usize)>,
    /// What the newest note's routes moved each Snail's weightings by at the end of its last chunk, which the Snails
    /// take for the chunk ahead, a Snail belonging to the whole instrument.
    pub(super) noted_weights: [[f64; WEIGHTED_COUNT]; LFO_COUNT],
    /// What the newest note's routes moved each effect block's knobs by at the end of its last chunk.
    pub(super) noted_knobs: KnobMoves,
    /// The oscillators' own tuning in cents, an engine of one oscillator's Detune and Fine together.
    pub(super) tuning_cents: f64,
    pub(super) reads_env3: bool,
    pub(super) last_pitch: Option<f64>,
    pub(super) newest: u64,
    pub(super) random: Random,
}

impl Modular {
    /// Filter a chunk that every note was summed into, where the notes share one filter.
    pub(super) fn filter_shared(&self, state: &mut FilterState, buffer: &mut [f32]) {
        let (Some(filter), false) = (&self.filter, self.own_filter) else {
            return;
        };
        for (place, sample) in buffer.iter_mut().enumerate() {
            let moves = FilterMoves {
                octaves: self.shared_octaves[place],
                resonance: self.shared_resonance[place],
            };
            let out = filter.process(state, *sample as f64, moves);
            *sample = out as f32;
        }
    }

    /// Whether a note rings past its end, by an envelope of its oscillator's own that nothing else closes.
    pub(super) fn rings_out(&self) -> bool {
        self.oscillator.rings_out() && !self.env1_to_amp
    }
}
