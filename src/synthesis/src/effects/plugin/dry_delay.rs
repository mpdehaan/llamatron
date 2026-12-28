// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dry sound of a plugin effect, delayed as much as the plugin's own sound, so that a Mix or a Bypass blends two
//! sounds that are in time.

use llamatron_math::constants::units::PAIR;

use crate::dsp::delay_line::{DelayLine, ReadPoint};
use crate::dsp::MOST_FRAMES;

/// The longest delay there is always room for, in samples: over a second at 48 kHz. A plugin that reports a longer
/// one as its effect is made is given room for that.
const ROOMY_DELAY: usize = 65_000;

/// Both sides of what came in, and of the last chunk as it comes out delayed.
pub(super) struct DryDelay {
    lines: [DelayLine; PAIR],
    delayed: [Vec<f32>; PAIR],
    /// The longest delay the lines have room for, and how far back they were read last, in samples.
    longest: usize,
    delay: usize,
}

impl DryDelay {
    /// Room for a delay in samples, none of it played yet.
    pub(super) fn new(delay: usize) -> DryDelay {
        let longest = delay.max(ROOMY_DELAY);
        DryDelay {
            lines: std::array::from_fn(|_| DelayLine::new(longest)),
            delayed: std::array::from_fn(|_| vec![0.0; MOST_FRAMES]),
            longest,
            delay,
        }
    }

    /// Take in a chunk of both sides, and work out the chunk that is so many samples late; where the delay is another
    /// than the last chunk's, the chunk fades from the one to the other.
    pub(super) fn take(&mut self, sides: [&[f32]; PAIR], delay: usize) {
        let delay = delay.min(self.longest);
        let mut point = ReadPoint::new(delay);
        point.glide_from(ReadPoint::new(self.delay), 0.0);
        self.delay = delay;
        for ((line, delayed), side) in self.lines.iter_mut().zip(&mut self.delayed).zip(sides) {
            let frames = side.len();
            for (place, (delayed, sample)) in delayed.iter_mut().zip(side).enumerate() {
                line.push(f64::from(*sample));
                let left = (frames - 1 - place) as f64 / frames as f64;
                *delayed = point.at(line, 0, left) as f32;
            }
        }
    }

    /// The first samples of the last chunk's delayed sides.
    pub(super) fn sides(&self, frames: usize) -> [&[f32]; PAIR] {
        self.delayed.each_ref().map(|side| &side[..frames])
    }

    /// Go on from what another has taken in, which is thrown away after.
    pub(super) fn carry(&mut self, from: &mut DryDelay) {
        for (line, old) in self.lines.iter_mut().zip(&mut from.lines) {
            line.carry(old);
        }
        self.longest = self.longest.max(from.longest);
        self.delay = from.delay;
    }

    /// Forget all that was taken in.
    pub(super) fn reset(&mut self) {
        self.lines.iter_mut().for_each(DelayLine::reset);
    }
}
