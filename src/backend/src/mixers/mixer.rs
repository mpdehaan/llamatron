// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One mixer: the stereo sum of what plays into it, through its Character, its effects and its Volume.

use llamatron_names::spec;
use llamatron_names::wav::STEREO;
use rmpv::Value;

use crate::engine::MOST_FRAMES;
use crate::parts::effects::chain::{ChainInput, EffectChain};
use crate::parts::synth::amp::{self, AmpPart, AmpState, Opening};
use crate::protocol::values::{field, list, number};

/// An Amp held fully open, which is what a mixer's Character is: the Amp's curve with no note to follow.
const OPEN: Opening = Opening {
    level: 1.0,
    moved: 1.0,
};

pub struct Mixer {
    character: AmpPart,
    sides: [AmpState; STEREO],
    effects: EffectChain,
    volume: f64,
    pub(super) left: Vec<f32>,
    pub(super) right: Vec<f32>,
}

impl Mixer {
    /// A mixer from its spec: its Volume from 0 to 1, its Character as an Amp's spec, and its effects; a missing spec is
    /// a mixer that changes nothing.
    pub fn compiled(spec: Option<&Value>, rate: f64) -> Mixer {
        let empty = Value::Nil;
        let spec = spec.unwrap_or(&empty);
        let character = field(spec, spec::CHARACTER).unwrap_or(&empty);
        Mixer {
            character: amp::compiled(character),
            sides: [AmpState::default(); STEREO],
            effects: EffectChain::compiled(list(spec, spec::EFFECTS), ChainInput::Stereo, rate),
            volume: number(spec, spec::VOLUME, 1.0).clamp(0.0, 1.0),
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
        }
    }

    /// Empty the sum for a chunk of frames.
    pub(super) fn clear(&mut self, frames: usize) {
        self.left[..frames].fill(0.0);
        self.right[..frames].fill(0.0);
    }

    /// Add an instrument's two sides at a level each, from 0 to 1.
    pub(super) fn add(&mut self, sides: (&[f32], &[f32]), gains: (f32, f32)) {
        add_at(gains.0, sides.0, &mut self.left);
        add_at(gains.1, sides.1, &mut self.right);
    }

    /// Run a chunk of the sum through the Character, the effects and the Volume, in place.
    pub(super) fn finish(&mut self, frames: usize) {
        let (left, right) = (&mut self.left[..frames], &mut self.right[..frames]);
        if !self.character.is_transparent() {
            let [left_side, right_side] = &mut self.sides;
            shape(&self.character, left_side, left);
            shape(&self.character, right_side, right);
        }
        self.effects.apply_stereo(left, right, ChainInput::Stereo);
        if self.volume < 1.0 {
            let volume = self.volume as f32;
            for sample in left.iter_mut().chain(right.iter_mut()) {
                *sample *= volume;
            }
        }
    }

    /// Whether its effects still sound after their input ends.
    pub(super) fn tail_samples(&self) -> usize {
        self.effects.tail_samples()
    }

    pub fn reset(&mut self) {
        self.sides = [AmpState::default(); STEREO];
        self.effects.reset();
    }

    pub fn seed(&mut self, number: u64) {
        self.effects.seed(number);
    }

    pub fn set_tempo(&mut self, tempo: f64) {
        self.effects.set_tempo(tempo);
    }
}

fn shape(character: &AmpPart, state: &mut AmpState, samples: &mut [f32]) {
    for sample in samples.iter_mut() {
        *sample = character.process(state, *sample as f64, OPEN) as f32;
    }
}

fn add_at(gain: f32, played: &[f32], sum: &mut [f32]) {
    for (sample, played) in sum.iter_mut().zip(played) {
        *sample += played * gain;
    }
}
