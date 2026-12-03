// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The right channel of a stereo instrument, whose left channel is the patch's own buffer. A mono instrument has none.

use crate::dsp::stereo_chorus::StereoChorus;
use crate::engine::MOST_FRAMES;
use crate::instrument::patch::modular::Modular;
use crate::parts::effects::Effect;
use crate::parts::synth::filters::FilterState;

pub(crate) struct RightChannel {
    pub(super) buffer: Vec<f32>,
    /// The same effects as the left channel's, with memories of their own.
    pub(super) effects: Vec<Effect>,
    pub(super) shared: FilterState,
    pub(super) chorus: Option<StereoChorus>,
}

impl RightChannel {
    pub(super) fn new(effects: Vec<Effect>, chorus: Option<StereoChorus>) -> RightChannel {
        RightChannel {
            buffer: vec![0.0; MOST_FRAMES],
            effects,
            shared: FilterState::default(),
            chorus,
        }
    }

    pub(super) fn reset(&mut self) {
        self.shared.reset();
        for effect in self.effects.iter_mut() {
            effect.reset();
        }
        if let Some(chorus) = self.chorus.as_mut() {
            chorus.reset();
        }
    }

    pub(super) fn set_tempo(&mut self, tempo: f64) {
        for effect in self.effects.iter_mut() {
            effect.set_tempo(tempo);
        }
    }

    pub(super) fn tail_samples(&self) -> usize {
        self.chorus.as_ref().map_or(0, StereoChorus::tail_samples)
    }

    /// The chorus on both channels, then the shared filter and the effects on the right.
    pub(super) fn finish(&mut self, modular: &Modular, left: &mut [f32]) {
        let right = &mut self.buffer[..left.len()];
        if let Some(chorus) = self.chorus.as_mut() {
            chorus.process(left, right);
        }
        modular.filter_shared(&mut self.shared, right);
        for effect in self.effects.iter_mut() {
            effect.apply(right);
        }
    }
}
