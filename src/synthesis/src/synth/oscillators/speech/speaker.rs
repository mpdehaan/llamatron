// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech as compiled: the renderer its Mode chose, and what a voice holds for either from sample to sample.

use super::computer::{Computer, ComputerState};
use super::toy::{Toy, ToyState};
use super::SpokenLine;
use crate::synth::oscillators::{OscillatorSample, SampledNote};

/// The renderer saying Speech's lines.
pub enum Speaker {
    Computer(Computer),
    Toy(Toy),
}

/// What a voice of Speech holds, for whichever renderer says its lines.
#[derive(Clone, Copy, Default)]
pub(crate) struct SpeakerState {
    computer: ComputerState,
    toy: ToyState,
}

impl Speaker {
    /// Start a voice saying a line, fitted to the seconds it must fit within.
    pub(crate) fn begin(&self, state: &mut SpeakerState, spoken: Option<SpokenLine>) {
        match self {
            Speaker::Computer(computer) => computer.begin(&mut state.computer, spoken),
            Speaker::Toy(toy) => toy.begin(&mut state.toy, spoken),
        }
    }

    /// Seed a voice's noise, and its source's phase, from the voice's own random number.
    pub(crate) fn free_run(&self, state: &mut SpeakerState, random: f64) {
        match self {
            Speaker::Computer(_) => Computer::free_run(&mut state.computer, random),
            Speaker::Toy(_) => Toy::free_run(&mut state.toy, random),
        }
    }

    #[inline]
    pub(crate) fn sample(&self, state: &mut SpeakerState, note: SampledNote) -> OscillatorSample {
        match self {
            Speaker::Computer(computer) => computer.sample(&mut state.computer, note),
            Speaker::Toy(toy) => toy.sample(&mut state.toy, note),
        }
    }
}
