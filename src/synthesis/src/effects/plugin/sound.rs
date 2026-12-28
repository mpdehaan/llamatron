// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plugin (VST3) as a block plays it: each chunk handed whole to its outside effect, then blended by its Mix with what
//! came in, which is delayed as much as the outside effect's sound; the sound passes as it came while it has no
//! outside effect, as before its plugin has loaded (4212).

use llamatron_math::constants::units::PAIR;

use super::dry_delay::DryDelay;
use super::OutsideEffect;
use crate::dsp::smoother::TwoPoleSmoother;
use crate::dsp::MOST_FRAMES;

/// What two sides are each scaled by to make their average.
const HALF: f32 = 0.5;
/// A Mix of the outside effect's sound alone.
const WHOLE: f64 = 1.0;

pub(crate) struct PluginEffect {
    outside: Option<Box<dyn OutsideEffect>>,
    dry: DryDelay,
    /// What came in on each side, made once, so that a chunk allocates nothing.
    input: [Vec<f32>; PAIR],
    /// The second side a mono chunk is played with.
    right: Vec<f32>,
    /// How many samples more it must play, after it was passed by, before what it is given now is heard.
    catching_up: usize,
}

impl PluginEffect {
    pub(crate) fn new(outside: Option<Box<dyn OutsideEffect>>) -> PluginEffect {
        let room = || vec![0.0; MOST_FRAMES];
        let delay = outside.as_ref().map_or(0, |outside| outside.delay());
        PluginEffect {
            outside,
            dry: DryDelay::new(delay),
            input: [room(), room()],
            right: room(),
            catching_up: 0,
        }
    }

    /// Whether it has an outside effect to play through, as once its plugin has loaded.
    pub(crate) fn has_outside_effect(&self) -> bool {
        self.outside.is_some()
    }

    /// How many samples later than it is given a sound it is heard, whether it plays or is passed by.
    pub(crate) fn delay(&self) -> usize {
        self.outside.as_ref().map_or(0, |outside| outside.delay())
    }

    /// Whether what it was given since it was last passed by is not heard yet.
    pub(crate) fn is_catching_up(&self) -> bool {
        self.catching_up > 0
    }

    /// Shape both sides of a chunk in place, blended with what came in by the Mix.
    pub(crate) fn play(&mut self, left: &mut [f32], right: &mut [f32], mix: &mut TwoPoleSmoother) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        let (left, right) = (&mut left[..frames], &mut right[..frames]);
        self.input[0][..frames].copy_from_slice(left);
        self.input[1][..frames].copy_from_slice(right);
        self.dry.take([left, right], self.delay());
        if let Some(outside) = self.outside.as_mut() {
            outside.shape(left, right);
        }
        self.catching_up = self.catching_up.saturating_sub(frames);
        // A whole Mix lets none of the dry sound through: what came in is blended as it is, with no line read.
        let [dry_left, dry_right] = match !mix.is_moving() && mix.value() == WHOLE {
            true => self.input.each_ref().map(|side| &side[..frames]),
            false => self.dry.sides(frames),
        };
        let dry = dry_left.iter().zip(dry_right);
        for ((left, right), (dry_left, dry_right)) in left.iter_mut().zip(right.iter_mut()).zip(dry)
        {
            let mix = mix.next_value() as f32;
            *left = dry_left + (*left - dry_left) * mix;
            *right = dry_right + (*right - dry_right) * mix;
        }
    }

    /// Pass a chunk of both sides by, as late as the outside effect would play it, which is given nothing.
    pub(crate) fn pass_by(&mut self, left: &mut [f32], right: &mut [f32]) {
        let delay = self.delay();
        self.dry.take([left, right], delay);
        self.catching_up = delay;
        if delay > 0 {
            self.copy_dry(left, right);
        }
    }

    /// Copy both sides of the last chunk's dry sound, as late as the outside effect's.
    pub(crate) fn copy_dry(&self, left: &mut [f32], right: &mut [f32]) {
        let [dry_left, dry_right] = self.dry.sides(left.len());
        left.copy_from_slice(dry_left);
        right.copy_from_slice(dry_right);
    }

    pub(crate) fn set_reserve(&mut self, spans: usize) {
        if let Some(outside) = self.outside.as_mut() {
            outside.set_reserve(spans);
        }
    }

    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        if let Some(outside) = self.outside.as_mut() {
            outside.set_tempo(tempo);
        }
    }

    /// Shape a mono chunk in place: played on both sides, their average the one side.
    pub(crate) fn play_mono(&mut self, buffer: &mut [f32], mix: &mut TwoPoleSmoother) {
        self.on_both_sides(buffer, |effect, left, right| effect.play(left, right, mix));
    }

    /// Pass a mono chunk by, as late as the outside effect would play it.
    pub(crate) fn pass_mono_by(&mut self, buffer: &mut [f32]) {
        self.on_both_sides(buffer, PluginEffect::pass_by);
    }

    /// Play a mono chunk as two like sides, their average the one side.
    fn on_both_sides(
        &mut self,
        buffer: &mut [f32],
        play: impl FnOnce(&mut PluginEffect, &mut [f32], &mut [f32]),
    ) {
        let frames = buffer.len().min(MOST_FRAMES);
        let mut right = std::mem::take(&mut self.right);
        right[..frames].copy_from_slice(&buffer[..frames]);
        play(self, &mut buffer[..frames], &mut right[..frames]);
        for (sample, other) in buffer.iter_mut().zip(&right) {
            *sample = (*sample + other) * HALF;
        }
        self.right = right;
    }

    /// Go on from the dry sound of the one an edit replaces.
    pub(crate) fn carry(&mut self, from: &mut PluginEffect) {
        self.dry.carry(&mut from.dry);
        self.catching_up = from.catching_up;
    }

    /// Forget the dry sound; the outside effect's state is its own process's.
    pub(crate) fn reset(&mut self) {
        self.dry.reset();
    }
}
