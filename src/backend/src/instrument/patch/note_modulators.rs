// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the instrument's own modulators, its LFOs, Snails and CCs, give the Mod Matrix for one note, a sample at a
//! time, while the note sounds and, for the filter the notes share, after it has ended.

use llamatron_synthesis::synth::matrix::{SourceValues, MATRIX_SLOTS};
use llamatron_synthesis::synth::modulators::controls::ControlBank;
use llamatron_synthesis::synth::modulators::{self, LfoBank, LFO_COUNT};
use llamatron_synthesis::synth::oscillators;

use crate::instrument::patch::modular::PartsVoice;

/// The modulators as one note reads them.
pub(super) struct NoteModulators<'a> {
    bank: &'a LfoBank,
    controls: &'a ControlBank,
    /// How far each LFO that follows the key, or that each note restarts, moves a sample at the note's own phase.
    steps: [Option<f64>; LFO_COUNT],
    /// How long each LFO+ takes to fade in, which rises by the note's own age, so that each note's vibrato eases in
    /// from its start; and whether any does.
    fades: [f64; LFO_COUNT],
    is_fading: bool,
}

/// A note at a sample its modulators are read at: the sample's place in the chunk, the note's age then, in seconds,
/// and the phases of the note's own LFOs, which each reading moves on.
pub(super) struct NoteSample<'a> {
    pub(super) at: usize,
    pub(super) age: f64,
    pub(super) lfo_cycles: &'a mut [f64; LFO_COUNT],
}

impl<'a> NoteModulators<'a> {
    pub(super) fn new(bank: &'a LfoBank, controls: &'a ControlBank, pitch: f64) -> Self {
        let frequency = oscillators::frequency_of(pitch);
        let fades = bank.fades();
        NoteModulators {
            bank,
            controls,
            steps: std::array::from_fn(|place| bank.voice_step(place, frequency)),
            fades,
            is_fading: fades.iter().any(|fade| *fade > 0.0),
        }
    }

    /// How many cycles each LFO that a route reads has gone through: the note's own, from its phases, and those that
    /// every voice shares.
    pub(super) fn cycles(&self, own: &[f64; LFO_COUNT]) -> [Option<f64>; LFO_COUNT] {
        std::array::from_fn(|place| match self.steps[place] {
            Some(_) => Some(own[place]),
            None => self.bank.cycles_of(place),
        })
    }

    /// How far each slot of the Mod Matrix moves its destination, by what the note last read.
    pub(super) fn slot_shares(
        &self,
        parts: &PartsVoice,
        sources: &SourceValues,
    ) -> [f64; MATRIX_SLOTS as usize] {
        self.bank.slot_shares(&parts.matrix, sources, self.controls)
    }

    /// Give the Mod Matrix the CCs, the LFOs and the Snails' outputs it reads at a sample of the note, the note's own
    /// LFO phases moving on by it.
    #[inline]
    pub(super) fn read(
        &self,
        parts: &PartsVoice,
        note: NoteSample<'_>,
        sources: &mut SourceValues,
    ) {
        let NoteSample { at, age, lfo_cycles } = note;
        for (value, number) in sources.controls.iter_mut().zip(&parts.matrix.controls) {
            *value = self.controls.at(*number, at);
        }
        for (number, (lfo, values)) in sources.lfos.iter_mut().zip(&self.bank.now).enumerate() {
            *lfo = match self.steps[number] {
                Some(step) => {
                    let step = self.bank.moved_step(number, at).unwrap_or(step);
                    self.bank.voice_value(number, &mut lfo_cycles[number], step)
                }
                None => values[at],
            };
        }
        for (slot, output) in &parts.snail_reads {
            sources.snails[*slot][*output] =
                self.bank.snail_now[*slot].get(at).map_or(0.0, |outputs| outputs[*output]);
        }
        if self.is_fading {
            for (lfo, fade) in sources.lfos.iter_mut().zip(self.fades.iter()) {
                *lfo *= modulators::faded_in(age, *fade);
            }
        }
    }
}

/// What the newest note leaves the filter the notes share, by which it goes on moving once that note has ended and
/// others still sound through it: the note's pitch and the sample it started at, the phases of its own LFOs, what the
/// Mod Matrix last read, and how far Env 2 and the note's key had moved the cutoff, in octaves.
#[derive(Clone, Copy, Default)]
pub(super) struct NewestNote {
    pub(super) pitch: f64,
    pub(super) start: i64,
    pub(super) lfo_cycles: [f64; LFO_COUNT],
    pub(super) sources: SourceValues,
    pub(super) octaves: f64,
}
