// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plugin (VST3) as a block plays it: each chunk handed whole to its outside effect, then blended with what came in
//! by its Mix; the sound passes as it came while it has no outside effect, as before its plugin has loaded (4212).

use super::OutsideEffect;
use crate::dsp::smoother::TwoPoleSmoother;
use crate::dsp::MOST_FRAMES;

/// What two sides are each scaled by to make their average.
const HALF: f32 = 0.5;

pub(crate) struct PluginEffect {
    outside: Option<Box<dyn OutsideEffect>>,
    /// What came in on each side, made once, so that a chunk allocates nothing.
    dry_left: Vec<f32>,
    dry_right: Vec<f32>,
    /// The second side a mono chunk is played with.
    right: Vec<f32>,
}

impl PluginEffect {
    pub(crate) fn new(outside: Option<Box<dyn OutsideEffect>>) -> PluginEffect {
        let room = || vec![0.0; MOST_FRAMES];
        PluginEffect { outside, dry_left: room(), dry_right: room(), right: room() }
    }

    /// Whether it has an outside effect to play through, as once its plugin has loaded.
    pub(crate) fn has_outside_effect(&self) -> bool {
        self.outside.is_some()
    }

    /// Shape both sides of a chunk in place, blended with what came in by the Mix.
    pub(crate) fn play(&mut self, left: &mut [f32], right: &mut [f32], mix: &mut TwoPoleSmoother) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        let (left, right) = (&mut left[..frames], &mut right[..frames]);
        self.dry_left[..frames].copy_from_slice(left);
        self.dry_right[..frames].copy_from_slice(right);
        if let Some(outside) = self.outside.as_mut() {
            outside.shape(left, right);
        }
        let dry = self.dry_left.iter().zip(&self.dry_right);
        for ((left, right), (dry_left, dry_right)) in left.iter_mut().zip(right.iter_mut()).zip(dry)
        {
            let mix = mix.next_value() as f32;
            *left = dry_left + (*left - dry_left) * mix;
            *right = dry_right + (*right - dry_right) * mix;
        }
    }

    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        if let Some(outside) = self.outside.as_mut() {
            outside.set_tempo(tempo);
        }
    }

    /// Shape a mono chunk in place: played on both sides, their average kept as the one side.
    pub(crate) fn play_mono(&mut self, buffer: &mut [f32], mix: &mut TwoPoleSmoother) {
        let frames = buffer.len().min(MOST_FRAMES);
        let mut right = std::mem::take(&mut self.right);
        right[..frames].copy_from_slice(&buffer[..frames]);
        self.play(&mut buffer[..frames], &mut right[..frames], mix);
        for (sample, other) in buffer.iter_mut().zip(&right) {
            *sample = (*sample + other) * HALF;
        }
        self.right = right;
    }
}
