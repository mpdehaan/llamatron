// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A voice of parts: the oscillator, the envelopes, the filter, the amp, the modulators and
//! the Mod Matrix an instrument's notes play through.

use llamatron_synthesis::dsp::smoother::EditGlide;
use llamatron_synthesis::dsp::Random;
use llamatron_synthesis::effects::knobs::KnobModulation;
use llamatron_synthesis::synth::amp::{AmpLevel, AmpState, CompiledAmp};
use llamatron_synthesis::synth::envelopes::{CompiledEnvelope, EnvelopeMemory, ENVELOPE_COUNT};
use llamatron_synthesis::synth::filters::{CompiledFilter, FilterModulation};
use llamatron_synthesis::synth::matrix::ModMatrix;
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::oscillators::CompiledOscillators;
use llamatron_synthesis::synth::struck::{StruckShare, StruckValue};

use crate::instrument::patch::note_modulators::NewestNote;
use crate::instrument::patch::shared_filter::{loudest, ChunkSamples, SharedFilter};

/// How far the filter the notes share is moved at a sample: its cutoff in octaves, and its resonance.
#[derive(Clone, Copy)]
pub(super) struct SharedFilterMove {
    pub(super) octaves: f64,
    pub(super) resonance: f64,
}

/// A voice of parts.
pub(crate) struct PartsVoice {
    pub(super) oscillator: CompiledOscillators,
    pub(super) envelopes: [CompiledEnvelope; ENVELOPE_COUNT],
    pub(super) memory: [EnvelopeMemory; ENVELOPE_COUNT],
    pub(super) filter: Option<CompiledFilter>,
    /// The Amp the voice ends in, which Env 1 opens (amp.rs).
    pub(super) amp: CompiledAmp,
    /// Whether the Amp acts once on everything the notes summed, after the shared filter, as a kit's does, each note
    /// then only scaled by its level; and the Amp's memory on each side there.
    pub(super) amp_on_whole: bool,
    pub(super) whole_amp: AmpState,
    pub(super) right_whole_amp: AmpState,
    pub(super) own_filter: bool,
    pub(super) shared: SharedFilter,
    pub(super) shared_octaves: Vec<f64>,
    pub(super) shared_resonance: Vec<f64>,
    /// Where the shared filter's movement last stood, moving from where the last note left it to the newest's while
    /// the filter rings, and how much of that move has still to go.
    pub(super) octaves: StruckValue,
    pub(super) resonance: StruckValue,
    pub(super) struck: StruckShare,
    /// What the newest note left the shared filter to go on moving by, once that note has ended.
    pub(super) newest_note: NewestNote,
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
    /// its movement and the whole sound's Amp where they stood; each envelope's memory of the notes before,
    /// where its part is of the same kind; and the shared source's clock. Each part's settings that move glide from
    /// where the old part had them, with as much of the old sound's edit glide left.
    pub(super) fn carry(&mut self, from: &PartsVoice, left: f64) {
        self.glide_from(from, left);
        self.random = from.random.clone();
        self.newest = from.newest;
        self.newest_bend = from.newest_bend;
        self.last_pitch = from.last_pitch;
        self.noted_weights = from.noted_weights;
        self.noted_knobs = from.noted_knobs;
        self.shared = from.shared;
        self.octaves = from.octaves;
        self.resonance = from.resonance;
        self.struck = from.struck;
        self.newest_note = from.newest_note;
        self.whole_amp = from.whole_amp;
        self.right_whole_amp = from.right_whole_amp;
        for place in 0..ENVELOPE_COUNT {
            let (part, was) = (&self.envelopes[place], &from.envelopes[place]);
            if std::mem::discriminant(part) == std::mem::discriminant(was) {
                self.memory[place] = from.memory[place];
            }
        }
        self.oscillator.carry_source(&from.oscillator);
    }

    /// Glide the settings of each part that move from where the parts an edit replaces had them, with as much of that
    /// edit's move left: the oscillators', the filter's and the Amp's. Each envelope glides from the level it gave, as
    /// its voice's state does (Patch::carry).
    fn glide_from(&mut self, from: &PartsVoice, left: f64) {
        self.oscillator.glide_from(&from.oscillator, left);
        if let (Some(filter), Some(old)) = (self.filter.as_mut(), from.filter.as_ref()) {
            filter.glide_from(old, left);
        }
        self.amp.glide_from(&from.amp, left);
        self.reads_env2 = self.env2_sweeps() || self.matrix_reads_env2;
    }

    /// Whether Env 2 sweeps the cutoff: To Filter on, and an Env amount the filter has or glides from.
    pub(super) fn env2_sweeps(&self) -> bool {
        self.env2_to_filter && self.filter.as_ref().is_some_and(CompiledFilter::is_swept)
    }

    /// Whether the Mod Matrix may move a filter the notes share: one is there, and a route.
    pub(super) fn moves_shared_filter(&self) -> bool {
        self.filter.is_some() && !self.own_filter && !self.matrix.routes.is_empty()
    }

    /// Set how far the filter the notes share is moved at a sample of the chunk: as given, or, while a note struck as
    /// the filter rang still moves it, on the way there from where the last note left it.
    #[inline]
    pub(super) fn move_shared(&mut self, at: usize, moved: SharedFilterMove) {
        let left = self.struck.next_left();
        self.shared_octaves[at] = self.octaves.moved(moved.octaves, left);
        self.shared_resonance[at] = self.resonance.moved(moved.resonance, left);
    }

    /// Filter a side of a chunk that every note was summed into, where the notes share one filter, its settings as far
    /// through an edit's glide as each sample stands.
    pub(super) fn filter_shared(
        &self,
        shared: &mut SharedFilter,
        side: ChunkSamples<'_>,
        edits: &EditGlide,
    ) {
        let (Some(filter), false) = (&self.filter, self.own_filter) else {
            return;
        };
        let ChunkSamples { samples: buffer, first } = side;
        let mut place = 0;
        while place < buffer.len() {
            let end = buffer.len().min(place + shared.span_left(first + place as i64));
            let given = loudest(&buffer[place..end]);
            // A filter at rest stays at rest, unrun, through the silence before what it is given, as it does where no
            // voice sounds.
            let from = if shared.rings() {
                place
            } else {
                buffer[place..end]
                    .iter()
                    .position(|sample| *sample != 0.0)
                    .map_or(end, |at| place + at)
            };
            for (at, sample) in buffer.iter_mut().enumerate().take(end).skip(from) {
                let moves = FilterModulation {
                    octaves: self.shared_octaves[at],
                    resonance: self.shared_resonance[at],
                    edit_left: edits.at(at),
                };
                *sample = filter.process(&mut shared.state, *sample as f64, moves) as f32;
            }
            shared.hear(first + end as i64 - 1, given.max(loudest(&buffer[from..end])));
            place = end;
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

    /// A chunk every note was summed into through the Amp, where the Amp acts on the whole sound, fully open, its
    /// settings as far through an edit's glide as each sample stands.
    pub(super) fn amp_whole(&self, state: &mut AmpState, buffer: &mut [f32], edits: &EditGlide) {
        if !self.amp_on_whole {
            return;
        }
        for (place, sample) in buffer.iter_mut().enumerate() {
            let open = AmpLevel { level: 1.0, moved: 1.0, edit_left: edits.at(place) };
            *sample = self.amp.process(state, f64::from(*sample), open) as f32;
        }
    }

    /// Whether a note rings past its end, by an envelope of its oscillator's own that nothing else closes.
    pub(super) fn rings_out(&self) -> bool {
        self.oscillator.rings_out() && !self.env1_to_amp
    }
}
