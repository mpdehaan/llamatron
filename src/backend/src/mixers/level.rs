// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level a sound is turned to, reached smoothly while the sound plays: a fade's gain, an instrument's Volume and Pan
//! on each side, and a mixer's Volume.

/// The level that passes a sound through untouched.
pub(crate) const FULL: f32 = 1.0;
/// How long a level takes to reach most of the way (all but a share of 1/e) to a new one, in seconds, so that a step
/// between two levels never clicks.
pub(crate) const SMOOTHING_SECONDS: f64 = 0.02;
/// How near the level to reach the level stands when it is taken to have reached it.
const SETTLED: f32 = 1.0e-6;

/// Whether the sound a level turns was silent through the last block, so that a new level is taken at once, or
/// sounded, so that it is reached smoothly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LastBlock {
    Silent,
    Sounded,
}

/// A sound's level: the level to reach, the level now, how far toward it each sample moves, and whether the sound was
/// silent through the last block.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SoundLevel {
    target: f32,
    current: f32,
    step: f32,
    last_block: LastBlock,
}

impl SoundLevel {
    /// A level standing where it is set, smoothed at a sample rate, on a sound not yet heard.
    pub(crate) fn new(level: f32, rate: f64) -> SoundLevel {
        let step = 1.0 - (-1.0 / (SMOOTHING_SECONDS * rate)).exp();
        SoundLevel {
            target: level,
            current: level,
            step: step as f32,
            last_block: LastBlock::Silent,
        }
    }

    /// Set the level to reach: at once where the sound was silent through the last block, so that a sound starting in
    /// this block, such as a drum's attack, is heard at the new level from its first sample, never at the old one while
    /// the level moves; smoothly where it sounded, so that the level never steps under a sound.
    pub(crate) fn aim(&mut self, target: f32) {
        self.target = target;
        if self.last_block == LastBlock::Silent {
            self.current = target;
        }
    }

    /// Go on from the level of the sound an edit replaces, heading to its own.
    pub(crate) fn carry(&mut self, from: &SoundLevel) {
        let target = self.target;
        *self = *from;
        self.aim(target);
    }

    /// Take the sound to have been silent through a block: the level stands at the level to reach, and takes a new one
    /// at once until the sound is heard again.
    pub(crate) fn rest(&mut self) {
        self.current = self.target;
        self.last_block = LastBlock::Silent;
    }

    /// Turn a block's sound, one side or both, to the level; a silent block rests the level, and a sound at full level
    /// and staying there passes through untouched.
    pub(crate) fn turn(&mut self, left: &mut [f32], mut right: Option<&mut [f32]>) {
        let heard = self.hear(left, right.as_deref());
        if heard == LastBlock::Silent || (self.current == FULL && self.target == FULL) {
            return;
        }
        for place in 0..left.len() {
            let level = self.next_level();
            left[place] *= level;
            if let Some(right) = right.as_deref_mut() {
                right[place] *= level;
            }
        }
    }

    /// The level as it is now, on its way to the one to reach.
    pub(crate) fn current(&self) -> f32 {
        self.current
    }

    /// Add a block's sound, turned to the level, to a sum; a silent block rests the level.
    pub(crate) fn add_turned(&mut self, played: &[f32], sum: &mut [f32]) {
        if self.hear(played, None) == LastBlock::Silent {
            return;
        }
        // A level that stands still takes a loop of its own, which works on several samples at once: with many
        // instruments the other costs a sixth more of the whole callback.
        if self.current == self.target {
            let level = self.current;
            sum.iter_mut().zip(played).for_each(|(sample, played)| *sample += played * level);
            return;
        }
        for (sample, played) in sum.iter_mut().zip(played) {
            *sample += played * self.next_level();
        }
    }

    /// Take a block's sound in, one side or both: a silent one, every sample nothing, rests the level.
    fn hear(&mut self, left: &[f32], right: Option<&[f32]>) -> LastBlock {
        if left.iter().chain(right.unwrap_or_default()).all(|sample| *sample == 0.0) {
            self.rest();
        } else {
            self.last_block = LastBlock::Sounded;
        }
        self.last_block
    }

    /// The next sample's level, moved toward the level to reach.
    #[inline]
    fn next_level(&mut self) -> f32 {
        self.current += (self.target - self.current) * self.step;
        if (self.target - self.current).abs() < SETTLED {
            self.current = self.target;
        }
        self.current
    }
}
