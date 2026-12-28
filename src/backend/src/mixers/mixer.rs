// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One mixer: the stereo sum of what plays into it, through its Character, its effects and its Volume.
use llamatron_synthesis::dsp::smoother::SETTLED;
use llamatron_synthesis::dsp::MOST_FRAMES;
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::mixers::MixerChannel;
use llamatron_synthesis::synth::amp::{self, AmpLevel, AmpState, CompiledAmp};

use crate::constants::audio::STEREO;
use crate::mixers::level::SoundLevel;

/// An Amp held fully open, which is what a mixer's Character is: the Amp's curve with no note to follow.
const OPEN: AmpLevel = AmpLevel { level: 1.0, moved: 1.0, edit_left: SETTLED };

pub(crate) struct Mixer {
    character: CompiledAmp,
    sides: [AmpState; STEREO],
    effects: EffectChain,
    volume: SoundLevel,
    pub(super) left: Vec<f32>,
    pub(super) right: Vec<f32>,
}

impl Mixer {
    /// A song's mixer as it plays: its level, its Character and its effect blocks.
    pub(crate) fn compiled(mixer: &MixerChannel, rate: f64) -> Mixer {
        Mixer {
            character: amp::compiled(&mixer.character()),
            sides: [AmpState::default(); STEREO],
            effects: EffectChain::compiled(&mixer.playing_blocks(), ChainInput::Stereo, rate),
            volume: SoundLevel::new(mixer.level() as f32, rate),
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
        }
    }

    /// Empty the sum for a chunk of frames.
    pub(super) fn clear(&mut self, frames: usize) {
        self.left[..frames].fill(0.0);
        self.right[..frames].fill(0.0);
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
        self.volume.turn(left, Some(right));
    }

    pub(crate) fn seed(&mut self, number: u64) {
        self.effects.seed(number);
    }

    /// Go on from the sound of the mixer an edit replaces, which is thrown away after: what its Character remembers of
    /// each side, and its effects.
    pub(crate) fn carry_sound(&mut self, from: &mut Mixer) {
        self.sides = from.sides;
        self.effects.carry(&mut from.effects);
    }

    /// Go on from the Volume of the mixer an edit replaces, heading to its own.
    pub(crate) fn carry_volume(&mut self, from: &Mixer) {
        self.volume.carry(&from.volume);
    }

    pub(crate) fn set_plugin_reserve(&mut self, spans: usize) {
        self.effects.set_plugin_reserve(spans);
    }

    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        self.effects.set_tempo(tempo);
    }
}

fn shape(character: &CompiledAmp, state: &mut AmpState, samples: &mut [f32]) {
    for sample in samples.iter_mut() {
        *sample = character.process(state, *sample as f64, OPEN) as f32;
    }
}
