// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's effects in order. A mono sound stays mono until the first effect that is stereo.

use rmpv::Value;

use super::{compiled, Effect};
use crate::parts::effects::knobs::KnobMoves;

/// What the effects are given.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChainInput {
    Mono,
    Stereo,
}

pub struct EffectChain {
    left: Vec<Effect>,
    /// The right side's copy of each effect, which a stereo effect has no use for.
    right: Vec<Effect>,
    /// Where the sound becomes stereo, if it does.
    stereo_from: Option<usize>,
}

impl EffectChain {
    pub fn compiled(specs: &[Value], input: ChainInput, rate: f64) -> EffectChain {
        let left = compiled(specs, rate);
        let stereo_from = match input {
            ChainInput::Stereo => Some(0),
            ChainInput::Mono => left.iter().position(Effect::is_stereo),
        };
        let right = match stereo_from {
            Some(_) => compiled(specs, rate),
            None => Vec::new(),
        };
        EffectChain {
            left,
            right,
            stereo_from,
        }
    }

    pub fn is_stereo(&self) -> bool {
        self.stereo_from.is_some()
    }

    pub fn apply_mono(&mut self, buffer: &mut [f32]) {
        for effect in self.left.iter_mut() {
            effect.apply(buffer);
        }
    }

    /// Shape both sides. The right is only read once the sound has become stereo.
    pub fn apply_stereo(&mut self, left: &mut [f32], right: &mut [f32], input: ChainInput) {
        let stereo_from = self.stereo_from.unwrap_or(0);
        for (index, effect) in self.left.iter_mut().enumerate() {
            if index < stereo_from {
                effect.apply(left);
                continue;
            }
            if index == stereo_from && input == ChainInput::Mono {
                right.copy_from_slice(left);
            }
            if effect.is_stereo() {
                effect.apply_stereo(left, right);
                continue;
            }
            effect.apply(left);
            self.right[index].apply(right);
        }
    }

    pub fn reset(&mut self) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.reset();
        }
    }

    /// Go on from the motion of the effects an edit replaces, each from the one in its place.
    pub fn carry(&mut self, from: &EffectChain) {
        for (effect, old) in self.left.iter_mut().zip(&from.left) {
            effect.carry(old);
        }
    }

    pub fn seed(&mut self, number: u64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.seed(number);
        }
    }

    pub fn set_tempo(&mut self, tempo: f64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.set_tempo(tempo);
        }
    }

    /// Move each block's knobs, by its place.
    pub fn move_knobs(&mut self, moves: &KnobMoves) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.move_knobs(moves);
        }
    }

    /// How long the effects keep sounding after their input ends.
    pub fn tail_samples(&self) -> usize {
        self.left
            .iter()
            .map(Effect::tail_samples)
            .max()
            .unwrap_or(0)
    }
}
