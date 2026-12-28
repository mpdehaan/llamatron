// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much of a song the output's limiter turns down, and by how much: the song as a person hears it against the same
//! song before the limiter, a short block at a time.

use llamatron_playback::offline::RenderedSound;
use llamatron_synthesis::dsp::testing::{decibels, rms};

/// The samples of a block, about three thousandths of a second of both sides.
const BLOCK_SAMPLES: usize = 256;
/// The least a block is turned down for the limiter to have acted on it, in decibels, over the rounding of samples; and
/// the quietest block read.
const LEAST_TURNED_DOWN: f64 = 0.01;
const QUIETEST_BLOCK: f64 = 0.01;

/// The limiter's part in a song: the share of its blocks turned down, and the most any is, in decibels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LimiterUse {
    pub(crate) share: f64,
    pub(crate) most: f64,
}

impl LimiterUse {
    /// The limiter's part in a song, from its sound after the limiter and before it.
    pub(super) fn from_sounds(heard: &RenderedSound, before: &RenderedSound) -> LimiterUse {
        let mut acted = 0.0;
        let mut blocks = 0.0;
        let mut most = 0.0_f64;
        let heard = heard.samples.chunks(BLOCK_SAMPLES);
        for (heard, before) in heard.zip(before.samples.chunks(BLOCK_SAMPLES)) {
            blocks += 1.0;
            let turned_down = decibels_down(level_of(heard), level_of(before));
            if turned_down > LEAST_TURNED_DOWN {
                acted += 1.0;
                most = most.max(turned_down);
            }
        }
        LimiterUse {
            share: acted / f64::max(blocks, 1.0),
            most,
        }
    }

    /// Whether the limiter acts anywhere in the song.
    pub(crate) fn acts(&self) -> bool {
        self.share > 0.0
    }
}

fn level_of(samples: &[f64]) -> f64 {
    let samples: Vec<f32> = samples.iter().map(|sample| *sample as f32).collect();
    rms(&samples)
}

/// How far a block's level is under what it was, in decibels; nothing for a block too quiet to be turned down.
fn decibels_down(level: f64, before: f64) -> f64 {
    if before < QUIETEST_BLOCK {
        return 0.0;
    }
    decibels(before / level)
}
