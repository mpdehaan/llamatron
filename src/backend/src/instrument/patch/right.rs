// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The right channel of a stereo instrument, whose left channel is the patch's own buffer. A mono instrument has none.

use llamatron_synthesis::dsp::smoother::EditGlide;
use llamatron_synthesis::dsp::stereo_chorus::StereoChorus;
use llamatron_synthesis::dsp::MOST_FRAMES;
use llamatron_synthesis::effects::chain::ChainInput;

use crate::instrument::patch::modular::PartsVoice;
use crate::instrument::patch::shared_filter::{ChunkSamples, SharedFilter};

pub(crate) struct RightChannel {
    pub(super) buffer: Vec<f32>,
    /// What the other voices have added, while a fading voice is worked out alone.
    pub(super) set_aside: Vec<f32>,
    /// Whether the notes are stereo, or become so in the effects.
    pub(super) input: ChainInput,
    shared: SharedFilter,
    chorus: Option<StereoChorus>,
}

impl RightChannel {
    pub(super) fn new(input: ChainInput, chorus: Option<StereoChorus>) -> RightChannel {
        RightChannel {
            buffer: vec![0.0; MOST_FRAMES],
            set_aside: vec![0.0; MOST_FRAMES],
            input,
            shared: SharedFilter::default(),
            chorus,
        }
    }

    pub(super) fn carries_notes(&self) -> bool {
        self.input == ChainInput::Stereo
    }

    pub(super) fn reset(&mut self) {
        self.shared.reset();
        if let Some(chorus) = self.chorus.as_mut() {
            chorus.reset();
        }
    }

    /// Go on from the shared filter's state of the right channel an edit replaces.
    pub(super) fn carry(&mut self, from: &RightChannel) {
        self.shared = from.shared;
    }

    pub(super) fn tail_samples(&self) -> usize {
        self.chorus.as_ref().map_or(0, StereoChorus::tail_samples)
    }

    /// Whether the right's shared filter still rings.
    pub(super) fn shared_rings(&self) -> bool {
        self.shared.rings()
    }

    /// The chorus on both channels, then the shared filter on the right.
    pub(super) fn finish(
        &mut self,
        modular: &PartsVoice,
        left: ChunkSamples<'_>,
        edits: &EditGlide,
    ) {
        let ChunkSamples { samples: left, first } = left;
        let right = &mut self.buffer[..left.len()];
        if let Some(chorus) = self.chorus.as_mut() {
            chorus.process(left, right);
        }
        modular.filter_shared(&mut self.shared, ChunkSamples { samples: right, first }, edits);
    }
}
